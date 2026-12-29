# ADR-005 — Rich text: parley + fontique, editing on the nb-model CRDT, Typst for math

[Français](../../adr/ADR-005-texte.md) | **English** | [简体中文](../../zh-CN/adr/ADR-005-texte.md)

> English translation of the [French original](../../adr/ADR-005-texte.md). If there is any discrepancy, the French version prevails.

- **Status**: proposed (phase 1, implemented in `engine/crates/nb-text`); iPad values to be measured
- **Date**: November 13, 2026
- **Scope**: layout and editing of typed text (note body, text boxes, table cells), code blocks, formulas, "text only" view
- **Related documents**: `docs/PLAN_PRODUCTION.md` §3.1 (`nb-text`), §4 (phase 1), §7 (no. 13);
  `docs/INVENTAIRE_FONCTIONS.md` §5, §6; `docs/specs/ecrans/16-texte.md`;
  `docs/specs/etats-ui.md` §1.3, §1.8–1.10; `docs/specs/constantes-rendu.md` §12, §14;
  `docs/ANALYSE_REA.md` §3.2, §5; `docs/adr/ADR-002-modele-donnees.md`;
  `engine/crates/nb-text/README.md`

## Context

Notability's text layer combines a rich editor (styles, lists, checkboxes, quotes, colored code in 26 languages, links, the "/" menu, Markdown shortcuts), page layout (paginated text aligned to the paper lines, wrapping around images), right-to-left scripts, emoji and CJK, tables, LaTeX formulas and a "text only" view. The data model already exists (`nb-model`, ADR-002): character RGA, style marks anchored to character IDs, paragraph styles read at the preceding line break, checkboxes (`UpdateCheckbox`), tables. Everything must run on iPad, Mac, Windows, Linux, Android and Web (wasm32), and be drawn in the wgpu canvas of `nb-render`.

## Decisions

### 1. Layout: parley + fontique (and not cosmic-text)

| Option | Pros | Cons | Verdict |
|---|---|---|---|
| **parley 0.13 + fontique (chosen)** | Native rich text (range styles, superscript/subscript via `VerticalAlign`), bidi, HarfRust shaping; line breaking **controllable line by line** (`BreakLines`: x, width, backtrack) — exactly what wrapping and pagination need; bidi cursors and selections (`Cursor`, `Selection`); fontique: fallback per script, system fonts on the 3 desktop OSes, nothing on wasm | API still young (0.x) | Chosen |
| cosmic-text | Mature, integrated editor, swash rasterization | Less rich "attrs" styles (no vertical alignment), a single line width per buffer (line-by-line wrapping impossible without rewriting line breaking), separate `fontdb` system management from our needs | Rejected |
| Home-grown layout on rustybuzz | Total control | Bidi, UAX #14 line breaking, cursors: months | Rejected |

One `parley::Layout` **per paragraph**: each paragraph has its own alignment, direction and indents; a change only reshapes its paragraph (cache keyed by a hash of the content and style). Parley places glyphs horizontally (alignment included); **nb-text sets each line's y-coordinate itself**, which yields in one go:

- **pagination** (pages stacked without spacing, as in the model; a line that exceeds the text area moves to the top of the next page);
- **alignment to the paper lines** (baseline placed on the grid, two steps when the font is too large — "double line spacing");
- **wrapping**: for each line, the widest free interval between obstacles is passed to `BreakLines` (x, width); if the resulting line is taller than expected and crosses another obstacle, we go back (`revert`) and re-cut; with insufficient room, the line moves below the obstacle.

### 2. Editing: directly on the CRDT, without an intermediate model

`TextEditor` keeps the editing state (selection in visible ranks + stable anchors on character IDs to follow remote edits, goal column, input style, IME, menus) and emits `nb-model` ops (`insert_text`, `delete_text`, `set_char_style`, `set_paragraph_style`, `set_checkbox`, `ClearStyle`). After each command, it rereads a snapshot (`RichText::paragraphs`). Consequences:

- a single model, convergence guaranteed by `nb-model`; the editor realigns after remote ops (`sync_remote`);
- marks extend to the right: typed text inherits from the preceding character; when the desired style differs (start of paragraph, ⌘B on an empty selection, end of link), a corrective mark is placed in the same undo step;
- **grouped undo**: successive keystrokes (or deletions) less than **2 s** apart form a group (`UndoManager::begin_group/end_group`); any other command closes the group; Markdown shortcuts are a separate step (undo restores "#");
- the "checked" state only goes through `SetCheckbox` (a single-paragraph mark) so that a new line does not inherit it.

Fix to `nb-model` (additive): `undo::retain_owned_by` and the `Note::restorers` set. Without it, "type a, delete it, undo, undo" left the "a": the resurrection emitted by the undo changed the character's buffer and the inverse of the insertion no longer considered itself the owner. Ops emitted by undo and redo of the site now count as its own for characters. Found by the property test.

### 3. Output independent of the rendering engine

`DisplayList`: glyph runs (font = bytes + index, size, variation coordinates, color, synthetic bold/oblique) and decorations (filled or rounded rectangles, strokes, wavy lines, disks, paths), in paint order (backgrounds, glyphs, strokes). `nb-render` receives them through the `TextPainter` trait; `glyph_outline` gives a glyph outline for lyon tessellation (or an atlas). A CPU rasterizer (tiny-skia + swash, including COLR/sbix/CBDT color emoji) produces the reference images.

### 4. Syntax highlighting: syntect + two-face, pure-Rust regex

syntect with `fancy-regex` (Oniguruma, in C, would complicate wasm); two-face's grammars complement syntect's (TypeScript, Kotlin, Swift, Racket…): the **26 languages + plain text** of the reference are present (test). Light theme defined in code (scopes → palette). Results cached per block. tree-sitter-highlight was rejected: grammars in C, laborious wasm32-unknown-unknown compilation, 26 grammars to vendor.

### 5. Math: Typst engine, Libertinus Math font

| Option | Verdict |
|---|---|
| **Typst (typst 0.15, chosen)** | Pure Rust, TeX-quality typesetting with the OpenType MATH table (fractions, radicals, stretchy delimiters, matrices, limits), compiled to wasm by typst.app. Cost: ~150 crates, compile time, bigger binary (`math` feature, can be disabled) |
| ReX | Abandoned since 2019, own font, no reliable matrices |
| Home-grown layout | Months to approach TeX |
| KaTeX/MathJax | JavaScript: excluded outside Web |

LaTeX → Typst: converter written here (`math::latex_to_typst`) for the common subset (fractions, roots, indices, large operators, matrices, `cases`, `\left…\right`, accents, alphabets `\mathbb`…, `\text`, spaces). Font: Libertinus Math 7.051 (OFL, upstream version with the MATH table; the Google Fonts version lacks it). Output: glyphs and paths in the same `DisplayList`. **Fallback** without the `math` feature (or if compilation fails): `MathError`, the UI displays the LaTeX source in monospace.

### 6. Fonts

Only free fonts are shipped (`fonts/`, licenses included): Inter 4.1 (registered as "Inter", default 14 pt), JetBrains Mono (code, ligatures disabled), Noto Sans Arabic and Hebrew (RTL without system fonts), Libertinus Math. Proprietary desktop fonts come from the system or from a metric-compatible substitute. System fallback (CJK, emoji) goes through fontique; graphemes in emoji presentation (U+FE0F, ZWJ, flags) first target a color emoji font. On the Web, the shell registers its fallback fonts.

## Performance

A 50-page Letter note produced by `examples/perf.rs` (560 paragraphs, headings, lists, colored Rust code blocks, bold), `--release`, Intel Core i9-9880H, **heavily loaded machine** (load average 25 to 35: other agents running in parallel) — orders of magnitude:

| Measurement | Result |
|---|---|
| Note | 158,571 characters, 560 paragraphs, 2,169 lines, **53 pages** Letter |
| Embedded font database | 0.2 ms |
| Full field snapshot (`RichText::paragraphs`) | 26 ms (35 ms under heavy load) |
| Cold layout (shaping all paragraphs) | **113 ms** (140 to 170 ms under heavy load) |
| Warm layout (everything cached) | 1.2 ms |
| Typing: ops + snapshot kept up to date locally | 0.02 ms |
| Typing: relayout of the entire note | p50 **0.95 ms**, p95 1.07 ms |
| **Typing: total** | p50 **0.97 ms**, p95 **1.09 ms** |

Two optimizations were necessary (first measurement: 67 ms per keystroke):

1. the snapshot is no longer reread after a local keystroke or deletion: the editor keeps it up to date (`FieldSnapshot::apply_insert` / `apply_delete`). The inherited style is that of the preceding character, unless a mark ends right after it (end of link, end of style clearing) or at the start of a paragraph: we then reread the field. The property test verifies after each command that the snapshot is identical to the model;
2. the display items of each line are computed once per shaped paragraph and shared (`DisplayItem::Group`, offset by the line position): the display list of a 53-page note is rebuilt in 0.2 ms. `nb-render` can cache each group's geometry by pointer.

Relayout after a keystroke only reshapes one paragraph; the rest is the vertical replacement of the 2,169 lines (0.7 ms). Opening a note pays the cold layout (113 ms for 53 pages): eventually, shape only the visible pages first.

### wasm module size

Minimal `cdylib` facade, `wasm32-unknown-unknown`, `--release`, `opt-level = "s"`, LTO:

| Features | `.wasm` | gzip -9 |
|---|---|---|
| embedded fonts + highlighting (without `math`) | 7.3 MB | 3.7 MB |
| default (with `math`: Typst) | 33.2 MB | 12.1 MB |

The embedded fonts weigh 3.4 MB by themselves; Typst adds ~26 MB (standard library, ICU data, duplicated syntect grammars). **On the Web, `math` must be a second module loaded on demand** (or formulas rendered on the server), and fonts served separately rather than included. Both variants compile; running Typst in a browser has not yet been verified here (no wasm benchmark).

### Fonts loaded at runtime (addendum of November 14, 2026)

The main Web module exceeded its 7 MB budget because of the embedded fonts (3.4 MB raw, ≈ 1.9 MB gzip). Decision:

- `embedded-fonts` feature (default, native); the Web build removes it (nb-text, nb-render, nb-pdf and nb-app each have an `embedded-fonts` feature that propagates);
- without it, only a **minimal fallback** is included: instanced Inter (wght 400, opsz 14), ASCII, Latin-1, π and a few signs, 15.7 KB gzip — the same advance widths as Inter, so no layout jump when the real fonts arrive;
- **global font registry** (`nb_text::fonts`): the shell registers **packs** (`latin` required, then `mono`, `extended`, `arabic`, `hebrew`, `math`) produced by `hb-subset` (`fonts/web/build.sh`), or fallback fonts per script (CJK, emoji). Each engine (text, labels, formulas, export) resynchronizes on its next use and clears its caches;
- **invalidation**: `fonts_generation()` changes on every registration; `nb-app` compares the generation in `CanvasView::sync` and rebuilds the text layer, graphs and tiles;
- **export**: `fonts_ready()` (also `nb_pdf::export::fonts_ready()`); `PdfService::export` refuses as long as the `latin` pack is missing.

The `latin` pack weighs 244 KB gzip (roman + italic, `wght` axis kept, `opsz` instanced at 14: −30%); the rest is loaded on demand (`missing_packs`, `external_scripts`). The subsets are derived OFL fonts without a change to the internal family name: the registration family ("Inter", "Inter Extended") is set by the code.

## Consequences

- A single text engine for all platforms and for the text-only view, search, word count and export.
- `nb-render` only has to draw a list of glyphs and decorations.
- The `math` feature weighs on compilation; it remains separable.

## Follow-ups

1. Layout on open limited to the visible pages (lazy shaping of the rest); incremental snapshot also for Enter, paste and remote edits.
2. Measure on iPad: baseline on the paper lines, bullet and checkbox sizes, code block margins, exact behavior of Shift+Enter and of wrapping (one or two sides).
3. Spell checker: NSSpellChecker / ISpellChecker / Hunspell / browser implementations.
4. Wrapping on image contours (not just rectangles); hyphenation.
5. Conversion of `.ntb` marks (`nb-ntb`): mapping of paragraph attributes.
