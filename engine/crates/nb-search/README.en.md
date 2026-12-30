# nb-search — full-text search

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

Library search and in-note search (⌘F) for Dowze Note. Decisions: ADR-008.

## What is indexed

| Source | Segment (`SegmentKey`) | Entry | Highlight boxes |
|---|---|---|---|
| Title | `Title` | note state | no |
| Typed text (body, blocks, cells) | `Text(TextKey)` | ops / state | no (the text engine places the selection) |
| Comments | `Comment(id)` | ops / state | no |
| PDF text | `Pdf { asset, page }` | `PdfPageText` (characters and boxes from `nb-pdf`) | yes, one per character |
| Handwriting recognition | `Handwriting(page)` | `HandwritingResult` (words, boxes, strokes, alternatives) | yes, word box |
| Transcriptions | `Transcript { recording, start_ms }` | `TranscriptPart` | no (temporal position) |

## Usage

```rust
use nb_search::{SearchEngine, MemIndex};

let mut engine: SearchEngine<MemIndex> = SearchEngine::load(&store)?; // or TantivyIndex on native
engine.index_note(note_id, note.state());          // open, import
engine.on_ops(note_id, note.state(), &applied_ops); // afterwards: incremental
engine.set_pdf_text(note_id, &page_text);
let hits = engine.search("photosynth", 50, |id| !in_trash(id)); // grouped by note, snippets
let mut find = engine.find_in_note(note_id, "mitochondrie");     // ⌘F
find.next_hit(); find.prev_hit();                               // ⌘G / ⌘⇧G
engine.persist(&mut store)?;                                     // settings `search/doc/<uuid>`
```

## Queries

- **Folding**: lowercase, accents removed (NFKD), ligatures `œ → oe`, `æ → ae`, `ß → ss`.
  “ÉTÉ”, “ete” and “été” are equivalent. The returned positions are those of the original
  text (in characters).
- **Prefix**: the last word while typing (no trailing space), or any word followed by `*`.
- **Typos**: edit distance 0 up to 4 letters, 1 from 5 to 8, 2 beyond.
- A note matches if **all** words are present. BM25 score (k1 = 1,2, b = 0,75); the
  title counts double; exact > prefix > fuzzy.

## Index

- `MemIndex`: pure Rust, sorted dictionary (prefixes by range), all targets.
- `TantivyIndex` (`tantivy` feature, default, native only): tantivy 0.27 in RAM
  with our tokenizer. tantivy does not compile for `wasm32-unknown-unknown` (dependency
  `getrandom` with no web backend).

Both indexes are rebuilt at startup from the persisted documents. A note's document
is also used for snippets and ⌘F.

## Measurements

Release, Apple Silicon, 5 000 synthetic notes of 300 words (`cargo test -p nb-search --release -- --ignored`):

| Index | Indexing | Query (average) | Persistence | Reload |
|---|---|---|---|---|
| `MemIndex` | 1,6 s | 3,8 ms | 26 ms (14,3 MB) | 1,5 s |
| `TantivyIndex` | 0,7 s | 2,8 ms | 17 ms | 0,8 s |

Both indexes return the same results on the benchmark query set.

## Tests

`cargo test -p nb-search` covers:

- folding;
- the same suite on both indexes;
- incremental indexing from ops;
- PDF and handwriting boxes;
- previous / next navigation;
- persistence and reloading.

The benchmark is marked `#[ignore]`.
