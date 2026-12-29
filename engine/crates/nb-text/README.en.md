# nb-text — rich text in Dowze Note: layout and editing

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

`nb-text` lays out and edits the typed text of a note: the note body (paged or without
pages), text boxes, table cells, LaTeX formulas, and the “text only” view. It
corresponds to the `nb-text` line of the plan (`docs/PLAN_PRODUCTION.md` §3.1) and to the “full text
layer” of phase 1 (§4, difficult feature no. 13). Decisions: `docs/adr/ADR-005-texte.md`.

The text **lives in `nb-model`** (character RGA, style marks anchored to characters,
paragraph styles read at the preceding line break, checkboxes, tables, and cells). This crate does
not duplicate the model: it reads snapshots from it and emits ops with the editing helpers of
`Note`.

```text
src/
  style.rs      default values (Inter 14, #171a20, links #4278ff), preset styles,
                sizes 8…72 and bounds 4–144, Desktop fonts, box 240×120 (3,10,5,5), theme
  fonts.rs      embedded fonts (OFL) + system fonts (fontique), family stacks, fallback
  snapshot.rs   snapshot of a field: styled paragraphs, ranks ↔ UTF-8 bytes
  layout.rs     parley layout: styles, lists and numbers, checkboxes, quotes, code
                blocks, bidi, paper lines, wrapping, pagination, per-paragraph cache
  display.rs    renderer-independent output (positioned glyphs, decorations),
                TextPainter trait (hook for nb-render), glyph outlines
  geometry.rs   touch → position, caret, selection rectangles, arrows (bidi, column)
  editor.rs     TextEditor: selection, input, IME, grouped undo (2 s), Markdown
                shortcuts, “/” and “:” menus, formatting, links, keyboard, paste
  highlight.rs  syntax highlighting (27 entries: 26 languages + plain text)
  clipboard.rs  rich fragment (Dowze Note JSON), plain text, HTML, Markdown
  html.rs       HTML export, tolerant HTML import (browsers, Word, Google Docs)
  markdown.rs   import (pulldown-cmark) and Markdown export
  slash.rs      “/” menus (9 commands, fuzzy filter) and “:” (emojis)
  find.rs       search (case, accents, whole word) and replace
  spell.rs      platform spell-checker hook, per-paragraph cache
  table.rs      tables: reading, cell layout, axes, sizes, header
  math.rs       LaTeX → Typst math syntax → glyphs and outlines (Libertinus Math)
  textbox.rs    text boxes: fixed size, auto height, width fitted to text
  textonly.rs   text-only view, reading order, word count, eligibility
  raster.rs     reference CPU rendering (tiny-skia + swash) for test images
fonts/          Inter, JetBrains Mono, Noto Sans Arabic/Hebrew, Libertinus Math + OFL licenses
golden/         reference images (inspected by eye)
```

## Usage

```rust
use nb_model::op::BODY_TEXT;
use nb_model::prelude::*;
use nb_text::{layout::Flow, style::LETTER, TextEditor, TextEngine};

let mut note = Note::new(NoteHeader::default(), SiteId(1));
note.append_page();
let mut engine = TextEngine::default();          // embedded + system fonts
let mut ed = TextEditor::new(&note, BODY_TEXT);
ed.insert_text(&mut note, "# ", 0);              // Markdown shortcut → Heading 1
ed.insert_text(&mut note, "Chapitre 1", 50);
let flow = Flow::paged(LETTER, 36.0);            // 612 × 792, margins 36
let layout = engine.layout(ed.snapshot(), &flow, &ed.overlay());
let caret = layout.caret_rect(ed.selection.caret_pos(), 1.5);
// nb-render: layout.display.paint(&mut mon_peintre); tests: raster::render_png(...)
```

Loop of a shell: event → `TextEditor` (keyboard `handle_key`, pointer
`pointer_down/drag/up`, IME `set_preedit/commit_preedit`, clipboard `copy/paste`) →
`engine.layout(snapshot, flow, overlay)` → `display` + caret geometry. Remote ops
are followed by a `sync_remote` (the selection follows the characters). Timestamps (`now`, in
ms) come from the host: the crate has neither clock nor thread.

## What is covered

| Area | Detail |
|---|---|
| Character styles | bold, italic, underline, strikethrough, highlight, color, font, size, superscript, subscript (size × 0.7), inline code (monospace + background), link (`#4278ff` underlined) |
| Paragraphs | alignment (natural, left, center, right), line spacing, indents (8 levels, 24 pt), direction (natural, LTR, RTL) |
| Lists | bullets (●, ○, ■ by level), numbers (1., a., i. by level; counters reset by a non-numbered paragraph or another list at the same level), checkboxes (checked: white check on blue, dimmed text); markers on the right in RTL |
| Blocks | quotes (vertical bar), code blocks (rounded background, monospace, no ligatures, highlighting, info for the language selector and the Copy button) |
| Scripts | full bidi (parley), embedded Arabic and Hebrew, CJK and color emojis via system fonts, graphemes respected by the caret and deletion |
| Flow | width, pagination (pages stacked without gaps, margins), no pages, paper lines (baseline on the grid, two steps if the font is too large), wrapping around rectangles (widest segment or pass below) |
| Text boxes | 240 × 120 by default, margins (3, 10, 5, 5), auto height, width fitted to text, overflow at fixed size |
| Editing | caret and selection (character, word, line, paragraph; Shift; goal column), touch handles, IME, 2 s grouped undo, Markdown (`#`, `##`, `###`, `-`, `*`, `1.`, `[]`, `[x]`, `>`, ```` ``` ````, ```` ```langage ```` + Enter), Enter/Backspace in lists, Shift+Enter in a quote, Tab/Shift+Tab, “/” menu, “:” menu, shortcuts ⌘B/I/U, ⌘⇧X, ⌘., ⌘,, ⌘K, ⌘⇧C, ⌘E, ⌘A/Z/⇧Z/C/X/V/⇧V/F |
| Clipboard | Dowze Note rich format (`application/x-dowze-note-rich-text+json`), HTML, Markdown, plain text; “paste adapting the style” |
| Search | occurrences in a field or the whole note, case/accents/whole word, next/previous, replace all (one undo step) |
| Tables | rows, columns, widths, heights (grown to fit content), header, insert/delete rows and columns, editable cells, touch, resize borders |
| Math | LaTeX → Typst (fractions, roots, subscripts/superscripts, sums, integrals, matrices, cases, `\left…\right`, accents, alphabets, `\text`) |
| Text only | sections in reading order (body, then blocks top to bottom), 640 pt column, word count, eligibility |

## Fonts

| File | Role | License |
|---|---|---|
| `InterVariable.ttf`, `InterVariable-Italic.ttf` (4.1) | default text (registered as “Inter”) | SIL OFL 1.1 (`Inter-OFL.txt`) |
| `JetBrainsMono.ttf`, `JetBrainsMono-Italic.ttf` (2.304) | code | SIL OFL 1.1 |
| `NotoSansArabic.ttf`, `NotoSansHebrew.ttf` | right-to-left without system fonts (Web, tests) | SIL OFL 1.1 |
| `LibertinusMath-Regular.otf` (7.051) | formulas (OpenType MATH table) | SIL OFL 1.1 |
| `web/*.ttf` | HarfBuzz subsets of the above fonts (Web packs, minimal fallback) | SIL OFL 1.1 (Inter and JetBrains Mono declare no reserved font name: subsets allowed under the same name) |

The ten other Desktop fonts (Arial, Times New Roman, Courier New, Verdana, Tahoma, Trebuchet
MS, Georgia, Comic Sans MS, Helvetica, Calibri) are proprietary: they come from the system
when it has them, otherwise from a metric-compatible substitute if installed (Liberation, Arimo, Tinos,
Cousine, Carlito), otherwise from Inter. On the Web, the shell serves the CJK and
emoji fallback fonts on demand and registers them with `FontSystem::register_font` /
`add_script_fallback`.

## Fonts loaded at runtime (Web)

Without the `embedded-fonts` feature (default: enabled), the binary contains only the
fallback font `fonts/web/DowzeNoteFallback.ttf` (Inter instanced at wght 400, ASCII + Latin-1 + π and
a few signs, **15.7 KB gzip**). The shell loads the packs and registers them;
registration is global to the module, hence visible to all engines (text, graph labels, PDF export):

```rust
use nb_text::fonts::{self, FontPack};
fonts::register_pack_font(FontPack::Latin, bytes);          // once per file in the pack
fonts::register_fallback_font(cjk_bytes, &["Hani", "Hira", "Kana"]);
fonts::fonts_generation();   // changes on each registration → redraw
fonts::fonts_ready();        // latin pack present (before a PDF export)
fonts::missing_packs(text, has_code); fonts::external_scripts(text);
fonts::web_pack_manifest();  // JSON: packs, files, scripts
```

Each `TextEngine` resynchronizes at the start of `layout` and clears its caches if fonts
have arrived; `LabelShaper` and `MathRenderer` do the same. Since the fallback has the same
advances as Inter, Latin text is not laid out again when the `latin` pack arrives.

Packs (`fonts/web/`, regenerated by `fonts/web/build.sh` with `hb-subset`):

| Pack | Files | Raw | gzip -9 | brotli 11 |
|---|---|---|---|---|
| fallback (included) | `DowzeNoteFallback.ttf` | 32 KB | 16 KB | 14 KB |
| `latin` (required) | `Inter-Latin.ttf` + `-Italic` (basic Latin, Latin-1, Extended A/B, punctuation, `opsz` instanced) | 516 KB | 244 KB | 209 KB |
| `mono` | `JetBrainsMono-Latin.ttf` + `-Italic` | 293 KB | 145 KB | 130 KB |
| `extended` | `Inter-Extended.ttf` + `-Italic` (Greek, Cyrillic, Vietnamese, symbols) | 927 KB | 494 KB | 410 KB |
| `hebrew` | `NotoSansHebrew.ttf` | 113 KB | 71 KB | 62 KB |
| `arabic` | `NotoSansArabic.ttf` | 845 KB | 454 KB | 370 KB |
| `math` | `LibertinusMath-Regular.otf` | 589 KB | 452 KB | 383 KB |

First display of a Latin note: included fallback (16 KB) + `latin` (244 KB gzip) instead of
1.9 MB gzip embedded. CJK and emojis are not shipped (size): the shell serves its
fonts (e.g. Noto Sans CJK per script, Noto Color Emoji) and registers them with
`register_fallback_font`.

## Tests

```text
CARGO_TARGET_DIR=target-text cargo test -p nb-text                     # unit + integration
UPDATE_GOLDEN=1 CARGO_TARGET_DIR=target-text cargo test -p nb-text --test golden --test blocks
CARGO_TARGET_DIR=target-text cargo clippy -p nb-text --all-targets -- -D warnings
CARGO_TARGET_DIR=target-text cargo build -p nb-text --target wasm32-unknown-unknown
CARGO_TARGET_DIR=target-text cargo run --release -p nb-text --example perf
```

| File | Content |
|---|---|
| `src/*` (unit tests) | styles and bounds, fonts, snapshots, numbers, highlighting (27 grammars present), HTML and Markdown (round trip), menus, search, spell checker, LaTeX conversion |
| `tests/golden.rs` | styles, lists/quotes/code, bidi, paper lines + wrapping, IME + spelling errors |
| `tests/blocks.rs` | tables, formulas, text boxes, text-only view, pagination, cache; CJK + emojis (macOS) |
| `tests/editor.rs` | grouped undo, ⌘B on empty selection, Markdown, lists, menus, clipboard, IME, graphemes, links, search, geometry (touch ↔ caret round trip, up/down), checkboxes, remote edits, RTL, spell checker |
| `examples/perf.rs` | measurements (53-page note, typing) |
| `tests/props.rs` | proptest: 256 suites of 1 to 80 commands (typing, Enter, deletions, moves, selection, styles, lists, paste, IME, keys, clicks, undo/redo); after each step, snapshot = model, valid selection, layout covering the whole field, finite caret; at the end, everything undoes back to the empty field |

Reference images (`golden/`, scale 2): `styles`, `lists_quotes_code`, `bidi`,
`paper_lines_wrap`, `preedit_spelling`, `table`, `math`, `text_only` (compared to within 0.2% of
pixels, tolerance 24 per channel); `system_cjk_emoji` is rewritten on every run on
macOS (system fonts) and is used for inspection.

## Measured figures

`examples/perf.rs`, `--release`, Intel Core i9-9880H, machine shared with other agents
(orders of magnitude; details in `docs/adr/ADR-005-texte.md`):

| Measurement | Result |
|---|---|
| Test note | 158,571 characters, 560 paragraphs (headings, lists, highlighted Rust code, bold), 2,169 lines, 53 Letter pages |
| Cold layout | 113 ms |
| Warm layout | 1.2 ms |
| Typing in the middle of the note (ops + snapshot + full relayout) | p50 0.97 ms, p95 1.09 ms |
| Full field snapshot (re-read only after Enter, paste, remote ops) | 26 ms |

## Change made to `nb-model`

`undo::retain_owned_by` (new function, `retain_owned` unchanged) and a private
`Note::restorers` set: the ops emitted by undo and redo of a site count as its own for a
character's tombstone. Fixes “type a, delete it, undo, undo” which left the “a” behind
(found by `tests/props.rs`).

## Known limitations

- Wrapping: one segment per line (the widest), no text on both sides of a centered
  object. Rectangles only (no cut-out image outline).
- Paper lines: the baseline sits at `baseline_offset` above the line; the
  iPad value is to be measured.
- Empty paragraph: its height follows the input style only if it holds the caret.
- Search: no match spanning two paragraphs; accent folding limited to common Latin.
- Math: `&` alignment in `cases` and `aligned` remains approximate; unknown LaTeX
  commands rendered as text (warning returned by `latex_to_typst`).
- No system fonts on the Web: the shell must provide CJK and emojis.
- Wasm size (release, LTO): 7.3 MB without `math` (3.7 MB gzip), 33 MB with Typst (12 MB
  gzip): load math in a second module on the Web. Wasm execution not tested
  (compilation only).
- No hyphenation; no justification (absent from the reference).
