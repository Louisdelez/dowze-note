# ADR-008 — Full-text search

[Français](../../adr/ADR-008-recherche.md) | **English** | [简体中文](../../zh-CN/adr/ADR-008-recherche.md)

> English translation of the [French original](../../adr/ADR-008-recherche.md). If there is any discrepancy, the French version prevails.

- **Status**: accepted (phase 2, crate `engine/crates/nb-search`)
- **Date**: November 13, 2026
- **Related documents**: `docs/INVENTAIRE_FONCTIONS.md` §15; `docs/specs/persistance.md`;
  ADR-002 (data model); ADR-004 (storage); ADR-006 (PDF)

## Context

Search must cover, across the whole library, titles, typed text, PDF text, transcripts and handwriting recognition. Results are grouped by note, with snippets. Within a note, ⌘F highlights every occurrence and lets the user jump to the previous or next one, including on the canvas (PDF, handwriting).

Constraints:

- French: accents, case and ligatures;
- in-progress typing (prefix) and typos;
- the same results on all platforms, web included;
- incremental indexing from the op stream;
- at least 5,000 notes.

## Decisions

1. **A document model of our own, independent of the index.** Each note becomes a `SearchDoc`, that is, a list of typed segments: title, text field, comment, PDF page, handwriting page, transcript part.
   - Each segment keeps its original text and, if needed, one box per character: boxes from `nb-pdf`, or the box of the recognized word.
   - Snippets, ⌘F and highlighting on the canvas are computed on this document, not on the index. The index is only used to **find and rank notes**.
2. **Shared folding and splitting** (`fold`):
   - NFKD, combining marks removed, lowercase, ligatures `œ/æ/ß`;
   - each word keeps its character range in the original text;
   - the same code serves indexing, queries and highlighting, which avoids any offset between what is found and what is highlighted.
3. **Fixed query semantics**, the same for both indexes:
   - all words must appear in the note;
   - the last word is a prefix while typing, as is any word followed by `*`;
   - typos tolerated according to word length: 0, 1 or 2.
   - Ranking: BM25 (k1 = 1.2, b = 0.75), title ×2, and a weight per match type (exact 1, prefix 0.8, fuzzy 0.6).
4. **Two indexes behind a `SearchIndex` trait**:
   - **tantivy** natively. It is the fastest: 0.7 s to index 5,000 notes of 300 words, 2.8 ms per query. It receives our splitter.
   - **`MemIndex`** in pure Rust for the web: 1.6 s and 3.8 ms. **tantivy 0.27 does not compile for `wasm32-unknown-unknown`**, for lack of a `getrandom` backend for the web (verified in a test crate). Forcing `getrandom/wasm_js` would require a global compile option, imposed on the entire workspace; we do not do that.

   Both indexes return the same notes on the benchmark query set.
5. **Incremental indexing.**
   - `Indexer::on_ops` computes, from the applied ops, the segments touched: title, text fields (including deletion or resurrection of a block and its table cells), comments. It rereads these segments from the state.
   - External sources (PDF, handwriting, transcripts) have their own entry points. Their input types are defined here: `PdfPageText`, `HandwritingResult`, `TranscriptPart`.
6. **Persistence through `nb-store`.**
   - Documents of modified notes are written to the `search/doc/<uuid>` settings (postcard).
   - The index is rebuilt at startup: 0.8 to 1.5 s for 5,000 notes, in the background. This choice avoids having two index formats on disk and a risk of inconsistency after a hard stop.

## Consequences

- The web and native give the same results; only performance differs.
- A persistent index on disk (a tantivy directory natively) could replace the rebuild if libraries exceed a few tens of thousands of notes. The trait allows this without touching callers.
- The search document duplicates the note text: about 14 MB for 5,000 notes of 300 words. That is the price for snippets and ⌘F being available without opening the note.
- Study cards are not indexed for now.
