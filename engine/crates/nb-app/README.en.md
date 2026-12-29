# nb-app — Dowze Note application core

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

`nb-app` is the part of the application **shared by all shells**, all in Rust
(`docs/adr/ADR-001-interface.md`, the “100 % Rust” decision): Slint on desktop
(`apps/dowze-note-desktop`), **UIKit driven from Rust through `objc2`** on iPad and iPhone
(`apps/dowze-note-ios`; no SwiftUI), DOM on the Web (`apps/dowze-note-web`), Slint or Android views via
`jni`. All three shells consume the same API (`api::AppCore`, controllers, `CanvasView`). It contains the view models, the
commands and state machines of the P0/P1 screens (`docs/specs/ecrans/`), the rules in
`docs/specs/etats-ui.md`, the library controller on `nb-store` and the editor
controller that connects inputs to `nb-ink`, to `nb-model` ops and to `nb-render` rendering.

No UI here: the shells display the produced views and relay actions.

## Modules

| Module | Role | Specification |
|---|---|---|
| `types` | Shared plain data: color `0xRRGGBBAA`, text identifiers, pointer samples (pressure, altitude, azimuth, type), layout, paper, format | — |
| `ui_state` | **Focus mode** and **presentation** (left / right mirroring; Esc closes surfaces first, then focus, then presentation); a single modal (opening one replaces it), a popover + one child accepted by the parent, reopening = closing, changing tool closes, typing closes except “ / ” and emoji; a single side panel (480 px, 400–640); Esc closes the topmost surface; remembered settings section | etats-ui §0.2, §1.2, §3.4, §7.1 |
| `toolbox` | **Persisted** toolbox: instances (type + style + tray), copies (pen, pencil, highlighter, eraser, selection), hidden tools, 4 slots + floating; touch inactive = activate, active = tray; ruler/magnifier/mic = toggles; ink style → active tool if it draws, **otherwise highlighter**; “Shapes” remembers the last shape except the arrow; ⌘1…⌘9 on selectable tools; letters V H T P ⇧P E C R O D Y A L; tray ≤ 8 presets; customization via a working copy (OK / discard) | 11, 12, 13, etats-ui §1.1, §9 |
| `zoom` | % relative to fit width; 10–100 % between 0,2× and 1× fit, 100–500 % up to 5×; steps of 25; menu 10…500; snap to fit below 6 % | 10 §4, §7 |
| `prefs` | JSON preferences (`setting` table): theme, **grid** view, **creation** sort, **5 searches**, **7 recent colors**, expanded folders, editor settings, toolbox | etats-ui §1.5, §3.2, §7.2 |
| `store` | Narrow traits `LibraryStore` and `NoteStore`, implemented once for any `StoreAccess` transport: `nb_store::server::StoreClient` on native (one writer thread per profile, broadcasts between windows) and single-thread `store::local::LocalServer` / `LocalClient` (Web, tests); `store::Server` / `store::Client` target aliases; `memory_server`, `sqlite_server`; distinct local site per editing session | ADR-004 |
| `library` | Collections (all, recent = last 10 opened, favorites, unfiled, deleted), folder/subject/divider tree (6 levels, sibling order, expansion), direct counter, creation with immediate rename, edit (color **or** emoji), recursive deletion to trash, move by drop before/inside/after (without loops), notes: create, rename (200 chars), duplicate (content copied), favorite, 30-day trash, recover (to “Unfiled” if the folder no longer exists), purge, drag and drop (whole selection), multi-selection, search (folders then notes), sort, view, empty states | 04, 05, 06 |
| `editor` | Open note: stacked pages (paged, pageless, whiteboard), fit-width opening 32 px below the page, bounded scrolling, zoom, page browser (2,5 s), add / delete / move / duplicate / bookmark page, paper and format (page or all), layout; tools: ink (`StrokeBuilder`, ruler, hold → perfect shape), whole-stroke eraser (faded preview then deletion on release) or exact eraser (vector cut), free or rectangle lasso, move, cut/copy/paste (offset), duplicate, recolor, delete, drawn shapes (8 types, 5–8 polygon, fill), laser, hand, writing magnifier, text (`nb-model` blocks, diff → ops); **grouped** undo (strokes less than 1 s apart, one eraser pass, one page change); “outside the pages” banner; write-ahead log (`flush`) and remote ops (`receive_remote`) | 08, 10, 11–16, 23, 32, 33, 35 |
| `canvas` (`canvas` feature) | `CanvasView`: `nb_render::Renderer` synchronized **by ops** (entities referenced since the last frame re-tessellated; pages/layout → rebuild), live layer (in-progress stroke in pieces, eraser, lasso, selection, shape, ruler, laser, magnifier frame), Zoom view panel, **image blocks** (crop, mirroring, rotation; bytes via `set_asset_source` or `provide_image`), PDF backgrounds, text layer, **thumbnails** of the note or of a page (`begin_thumbnail` → `Readback::try_take`, asynchronous readback, also in wasm; `thumbnail_png` blocking on native) | 23 |
| `images` | Image blocks: signature, dimensions, decoding (PNG, JPEG, GIF, WebP; `image` crate, reduced to 2048 px), a block's quad (corners + UV), insertion at the center of the view or at a drop point | 32 |
| `pdf` (`pdf` feature) | `nb-pdf`: PDF import as a note or at the end of the note, page backgrounds for `nb-render` **as non-blocking tiles** (`request_tile` → `Pending` then an area composed of `nb_pdf::tiles` tiles; `TileRenderer` threads on native, `PdfService::pump_backgrounds` outside the frame in wasm; whole page as fallback), PDF export (krilla), Office → PDF (`office` feature) | 07, 21 |
| `text` (`text` feature) | `nb-text`: layout of text boxes, tables, formulas (`math` feature) and pageless body; canvas text layer (`TextLayerProvider`: glyph outlines, backgrounds emitted after the text), exported PDF text (`nb_pdf::export::text::TextLayout`: bold, italic, bidi), formatting through `TextEditor` (bold, italic, underline, strikethrough, lists, sizes, colors, “ / ” commands), **editing block geometry in view coordinates** (`TextViewGeometry`: frame, caret, selection, touch → rank; for `UITextInput`, Scribble, Web IME) | 16 |
| `text_edit` (`text` feature) | **In-canvas editing**: `nb_text::TextEditor` session per field (text box, table cell, `BODY_TEXT` body in pageless layout); Text tool: touch → caret, double / triple click → word / paragraph, drag → selection, ⌘ + click → link; keyboard (`text_key`: arrows, deletions, Enter, Tab between cells, ⌘B/I/U/K/A/C/X/V/Z/F shortcuts, Markdown, “ / ” and “ : ” menus), input, IME composition, clipboard (text + HTML); links; search and replace across the whole note (highlighting, scrolling, one undo step for “all”); tables (insertion, rows / columns, header); formulas (insertion, LaTeX source, fitted size); state for the UI (`TextUi`: caret, frame, attributes, menus); live-layer marks (caret, selection, occurrences) | 16, 17 |
| `ntb` | Import / export of `.ntb` (`nb-ntb`); iOS `.note` with the `legacy-note` feature | 07, 21 |
| `engines` | Fallback traits (`TextEngine`, `PdfEngine`) and simple implementations, useful without the `text` / `pdf` features (minimal wasm) | — |
| `commands` | **Editing command layer shared by the three shells**: `EditCommand` (plain data) applied by `EditorController::apply` / `apply_with` (storage for images) → `EditReply`; `Command::Edit { handle, cmd }` of `AppCore` goes through the same path, as does the desktop shell. Groups (`CreateGroup` from `nb-model`), Z order (placement `z`), lock, page rotation, paste at a point, image blocks (rotate, mirror, crop) | 11–19, 23 |
| `crop` | Image block cropping: local frame ↔ document ↔ image pixels (mirroring included), eight handles clamped to the image, kept area left in place (origin, size and crop in one `ModifyBlocks` op) | 18 |
| `tabs` | Tabs of the open notes in a window (`NoteTabs`: opening activates or inserts after the active tab, closing activates the neighbor, 12 at most — the least recently used is evicted, move) and entries of the **note switcher** (`switcher_entries`: last opened then modified, title / snippet filter) | 39 |
| `colors` | TSV color wheel (point ↔ color, wheel image), TSV ↔ RGB conversions, color picked with the **eyedropper** (pixel placed on the paper) | 12 |
| `vectorize` | Image → ink: Otsu threshold, skeleton (Zhang–Suen), tracing along centerlines, simplification, estimated width; insertion as real ink strokes (one undo step) | 17 |
| `templates` | 12 page templates **drawn by Dowze Note** (generated vector PDFs: planners, Cornell, staves, tablature, graph paper, dots, hexagons, storyboard…), rendered previews, application as a new page or as the background of a page | 09 |
| `stickers` | Personal stickers: selection (ink, shapes) saved under a name with a thumbnail, persisted notebook (`dowzeNote.stickers`), centered insertion (one step) | 17 |
| `image_export` (`pdf` feature) | Pages as PNG / JPEG images (PDF export rendering, without GPU) | 21 |
| `search` | **Search** (`nb-search`): library engine (`SearchService`, in `LibraryController::search`) loaded from persisted documents (`search/doc/<uuid>`), updated **on every ops application** (`on_editor` after `flush` and `receive_remote`, `index_note` on open, `remove_note` on purge), **persisted at rest** (2 s after the last change) and completed at rest (notes without a document, 8 per pass); results grouped by note with **highlighted snippets** (`SearchHitView`, `SnippetView`: text, ranges, origin title / text / PDF / handwriting / transcription); the library view sorts by relevance and carries the snippets (`NoteCard::snippets`); ⌘F (`EditCommand::Find`) via `find_in_state`: accents, ligatures and case ignored, prefix, typos (fallback: `nb-text` substring; case / whole-word options: `nb-text`); `MemIndex` (all targets) or `TantivyIndex` (`tantivy` feature, native) | 04, 10 |
| `sync` | **Synchronization** (`nb-sync` / `nb-proto`), **disabled by default** (`dowzeNote.sync.url` setting empty): `SyncService` around the I/O-free client, executed against the store by `call_store`; commands `Flush` / `OpenNote` / `CloseNote` / `Presence` / `Mutation`; view `SyncRecord` (status, pending ops, peers, read-only notes, last error); `tick` (connection, frames, heartbeats, reconnect with increasing delay) returns note events, applied by `apply_event` (`RemoteOps` → `receive_all`, `Acks` → `on_ack`, `Transient` → `receive`, `NoteRevoked` → `EditorController::read_only`); transport provided by the shell (`SyncTransport`): native `sync::ws::WsTransport` (`sync-ws` feature, tokio-tungstenite on a thread, `ws://`), `nb_sync::web::WebSocketTransport` on the Web | 22, 54 |
| `study` | **Study cards**: decks and cards of the note (`Payload::Study` ops), new / learning / due counters, session (`StudyStart`, `StudyReveal`, `StudyRate` Again / Hard / Good / Easy with each button's due date, `StudyEnd`), reviews recorded in `nb-store` (`LibraryStore::append_review`) and replayed by `nb_model::study::Scheduler`; TXT / CSV / `.apkg` import (not in wasm) with the **3 000-card limit** checked before any write, CSV export | 51 |
| `formats` | **Other formats** (`nb-ntb`): text layer as Markdown, RTF, plain text (`EditCommand::ExportText`); **page images via `nb-render`** (`CanvasPageRenderer` implements the `PageRenderer` hook: offscreen canvas rendering, native); **images as pages** (`ImportImagesAsPages`, one page per image, one undo step per image, no partial import); **library archive** (`export_library` / `restore_library`, a note already present is restored as a copy or skipped) | 07, 21 |
| `learn` (`learn` feature, default, no dependency) | **Learn and AI through the server** (`docs/specs/api-serveur.md` §3 and §13; screens 24, 25, 28, 53): `LearnService` (synchronization address and token, **disabled** while it is empty), `LearnCommand` → `LearnReply` commands, `LearnRecord` view model, `LearnAction` actions for the shell; summary / key points / actions / quiz / flashcards / cloze texts / “Complete my notes” jobs (`POST /v1/ai/jobs` then SSE event stream, polling readback if the stream drops, cancellation), summary and completed notes inserted as a **text block in one undo step** (`insert_markdown`, Markdown → nb-text styles; `note_changed` refusal if the note has changed since the request), **flashcards written by the server** into the note's study decks (`Payload::Study` ops from the server replica, arrive through synchronization: never inserted by the client), quiz session (choice, skip, previous, “Explain to me”, score, server session), discussion about a note or the whole library (threads, SSE stream, automatic search, tools subject to approval: `read_note` / `create_note` executed by the server, `open_note` / `start_recording` / `open_learn` by the shell then result returned, stream resume, cancellation, replayed turn conflict, 4 images at most, 20 MB), rights and quotas (badge, block), MCP consent (`POST /v1/mcp/oauth/consent`, connected apps, revocation), YouTube import, server-side Office conversion (`/v1/assets` then `/v1/conversions`, PDF rendered by the shell); §21 catalog errors as French messages. `LearnTransport` transport: native `http::HttpThreadTransport` (HTTP/1.1 + SSE on `std::net`, `http://` only); `fetch` implementation to be provided by the Web shell. Fake server `learn::mock::MockLearnServer` (tests, screenshots) | 24, 25, 28, 53 |
| `audio` (`audio` feature, default; `audio-native` = cpal) | **Audio** (`nb-audio`): `AudioController` wraps the app's **single** `AudioService` (`native`: `CpalFactory` in `<données>/audio-streams`, `SystemKeepAwake`, `RealtimePlayer`; `new(service)` for the Web; `synthetic` for tests and screenshots); `AudioCommand` commands (record, stop, pause / resume, skip countdown, choose microphone, play / pause, play a recording, seek, ±10 s, drag, speed, voice, equalizer, touch entity / character / point → seek, rename, crop, split, merge, delete, reorder, export, reservations, interruptions) → `AudioReply`; `AudioRecord` view model (capture, timer, level meter, microphone, “recording in progress in…”, playback, position, timeline, list, settings, replay); ops timestamping (`stamp` → `EditorController::set_audio_time`), stroke: audio time at pen-down and `audio_duration` = pen-up − pen-down; events: `CommitRecording` (asset in `nb-store`, op **without an undo entry** `commit_untracked`, then `commit_settled`), `Commit` (`commit_group`, undoable), `StoreAsset`, toasts (`AudioNotice`, spec keys + French text); `recover` at startup; playback applied to the canvas (`CanvasView::apply_replay`: future ink dimmed or hidden, in-progress stroke gradually revealed) | 26 |
| `transcribe` (`transcribe` feature, **off by default**; native whisper.cpp, cmake required) | **Transcription** (`nb-transcribe`): `TranscribeController` (`native(store, cache)`: models in `<cache>/whisper`, resumes in `<cache>/transcribe-jobs`; `without_engine` on the Web); `TranscribeCommand` commands (start / cancel, language `auto` or a code among 100, model, download / cancel / delete a model, live on the audio's **PCM tap** (`set_live_tap`, ≈ 13 ms) with the stream's Ogg file as fallback, or on the file alone, copy all, go to passage → `Seek { timeline_ms }`); `tick` (job events, downloads, live); `TranscriptViewRecord` view model (one section per recording: state, progress, `mm:ss` segments filtered by segmentation, **current segment during playback**; stable + provisional live section; languages; models and download); persistence `transcript/<sha512>`; indexing `SearchService::set_transcript`; `transcript_hits` (instant of the found word); `.ntb` with `transcripts/<sha512>.json` (`write_ntb_with_transcripts`, `read_ntb_transcripts`) | 27 |
| `billing` (`billing` feature) | **Subscriptions and rights**: `BillingController` (last known rights in the `billing.entitlements` setting); `BillingCommand` → `BillingReply` (shell store and products, managed configuration, readback, purchase → `StoreAction` StoreKit 2 / Play Billing or Checkout URL, store result, Stripe return, restore, manage, trial, code); `BillingView` (`PlanView`: offer, due date, management, note and AI gauges, upgrade card, inactive organization; purchase state; policies); gates `check(Gate) → Decision` (allowed, hidden, upsell with purchase or “contact the administrator”) and `from_error`; `managed`: `ManagedConfigSource` provided by the shell, `Policies::effective` (MDM ∧ organization ∧ AI setting) | 43, 52, `docs/mdm/` |
| `calendar` (`calendar` feature) | **Calendar and meetings** (`nb-calendar`): `CalendarController` (loaded from the `calendar.state` setting); `CalendarCommand` → `CalendarReply` commands (Google / Microsoft connection with authorization URL to open, return `dowze-note://calendar-connected`, disconnection, ICS link read by the server or by the client, “Synchronize”, “I have no calendar”, manual events, series selection, bell, per-day pagination, “new note for this event” (folder per series or course, dated note, only once), courses / sessions / exams, reminder card (tick, ignore, save, join, do not notify again), syllabus import, `notify calendar_changed`); `CalendarView` view (connection state, Home state, displayed day, “Upcoming”, groups, courses, card, next wake-up, syllabus); I/O via `take_requests` / `HttpResponse`, notices via `take_notices`; `nb_app::calendar::nb_calendar` re-exports the form types (`ManualEventForm`, `ClassItem`, `DateItem`) for the shells | 49, 46 §4.4, 50 |
| `net` | Calendar and subscription in `AppCore`: single HTTP request queue (`TakeNetRequests` / `NetResponse`), views, reminder card on `Tick` | below |
| `i18n` | Current language and texts (`set_locale`, `t`, `t_args`, dates, times, numbers; `nb-i18n` crate, 23 languages) | below |
| `api` | Shell surface: `AppCore`, `Command`, `Reply`, `AppListener`, `*Record` records | below |

## Shell surface (`api`)

`api::AppCore` groups a library and its open editors. Contract:

* **Plain data**: `LibraryRecord`, `RowRecord`, `CardRecord`, `EditorRecord`, `ToolRecord`
  contain only numbers, booleans, strings, vectors; note and folder identifiers are
  hexadecimal strings (UUID); colors are `u32` `0xRRGGBBAA`.
* **Commands**: `AppCore::dispatch(Command) -> Reply` (enums with plain data):
  library (`CreateNote`, `RenameNote`, `TrashNote`, `MoveNote`, `ToggleFavorite`,
  `Duplicate`, `Restore`, `Purge`, `EmptyTrash`, `Search`, `CommitSearch`, `SelectCollection`),
  folders (`CreateOrganizer` folder / subject / divider, `RenameFolder`, `EditFolder`
  color **or** emoji, `DeleteFolder`, `MoveFolder` before / inside / after, `ToggleExpanded`),
  presentation (`SetSort`, `SetView`), editor (`OpenNote`, `CloseNote`, `Resize`, `SetInsets`,
  `Pointer` simple or full `PointerEvent`, `UpdateEstimated`, `TapTool`, `SetColor`,
  `SetWidthStep`, `Undo`, `Redo`, `ZoomStep`, `AddPage`). Each command persists the log.
* **Stylus input**: `PointerSample` carries pressure, altitude, azimuth, **roll** and an
  **estimation** identifier (iOS `estimationUpdateIndex`); `EditorController::update_estimated`
  (or `Command::UpdateEstimated`) corrects force / altitude / azimuth of an already-sent sample:
  the stroke is replayed at pen-up with the final values (a correction arriving after
  pen-up is rejected). When `nb-ink` exposes `StrokeBuilder::update_sample`, the live preview
  will also follow the corrections.
* **Content margins**: `Insets` (docked toolbox, safe area) via `resize_with_insets` /
  `set_insets` / `Command::SetInsets`: fit-to-width, 32 px opening below the top margin and
  scroll bounds take them into account.
* **Notifications**: `AppListener` (`library_changed`, `editor_changed`), `Send + Sync`. What does not
  go through commands (detailed views, `CanvasView`) is read on `core.lib` /
  `core.editors`; `AppCore::editing_text_geometry(handle)` gives the text block being edited.
* **Canvas**: outside this surface; the native shell creates a `canvas::CanvasView` on its
  GPU surface (`CAMetalLayer` / `SurfaceView`) with the `wgpu::Device` it obtains, and
  calls `render` on each frame with the panel's `EditorController`. Rich stylus inputs
  (coalesced, predicted, altitude, azimuth) go through `EditorController::pointer` with a full
  `PointerEvent`.

With the “100 % Rust” decision (ADR-001), the shells call `AppCore` directly in Rust:
no UniFFI binding is needed. The types remain plain data (`serde`) for
the Web shell (`wasm-bindgen`) and for a possible `jni` bridge on Android.

## Editing commands (`commands`)

Entity identifiers as text `"site:compteur"` (`entity_key`, `parse_entity_key`); coordinates
in view logical pixels; colors `0xRRGGBBAA`; enums as `u8` documented on
each variant.

| Family | Commands |
|---|---|
| Input, view | `Pointer { event }` (→ `Effect`), `Resize`, `SetInsets`, `UpdateEstimated`, `ZoomSet`, `ZoomStep`, `ZoomReset`, `ZoomBy`, `Scroll`, `Undo`, `Redo` |
| Selection | `SelectAll` (→ `Effect`), `ClearSelection`, `Cut`, `Copy`, `Paste { at }` (→ `Effect`), `Duplicate`, `Delete`, `Recolor`, `Restyle { width, stroke }`, `Group`, `Ungroup`, `ZOrder { op }` (front, forward, backward, background), `Lock`, `UnlockPage` (→ `Index`) |
| Images | `InsertImage { bytes, name, at }` (→ `Created`, storage required), `BeginCrop`, `CommitCrop`, `CancelCrop`, `ResetCrop`, `RotateImage`, `FlipImage` |
| Pages | `GoToPage`, `PageStep`, `AddPage { after }` (→ `Index`), `DeletePage`, `DuplicatePage`, `MovePage`, `RotatePage`, `ToggleBookmark`, `SetPaper { page, paper, size }`, `SetLayout` |
| Tools | `TapTool` (→ `Effect`, field `tap`: 0 activated, 1 tray, 2 toggle, 3 unknown), `ActivateTool { kind }`, `ToggleRuler`, `ToggleZoomView`, `SetColor` (also recolors the selection), `SetWidthStep`, `SetStroke`, `SetStabilization`, `SetEraser`, `SetSelectMode`, `SetShape`, `AddPreset`, `ApplyPreset`, `RemovePreset`, `SetDock` (top, bottom, left, right, free), `CustomiseBegin` / `Move` / `Duplicate` / `Hide` / `Unhide` / `Done` |
| Text | `SetText`, `TextFocus { id }` (`"site:compteur"` or `"body"`), `TextDone`, `TextEnd`, `FormatText { id, start, end, op, value, rgba }` (on the session selection if the field is being edited), `TextKey { key, shift, alt, ctrl, meta }`, `TextInsert`, `TextPreedit { text, cursor }`, `TextCommitPreedit`, `TextCancelPreedit`, `TextSetSelection`, `TextCopy`, `TextCut`, `TextPaste { plain, html, match_style }`, `TextSetLink`, `TextRemoveLink`, `TextLinkRequest`, `LinkAt { x, y }` |
| Search | `Find { query, case_sensitive, whole_word }`, `FindStep { dir }`, `ReplaceCurrent`, `ReplaceAll`, `FindClose` |
| Tables, formulas | `InsertTable { rows, cols, at }` (→ `Created`, first cell in edit), `TableOp { op }` (row below / above, column right / left, delete, header), `InsertMath { latex, at }` (→ `Created`), `SetMathLatex { id, latex }` |
| Note | `SetTitle { title }` (`AppCore` also updates the library), `Title` (→ `Title { title }`) |
| Templates | `InsertTemplate { id, size, landscape, accent, page }` (→ `Index`; `page` absent = new page at the end, otherwise background of the page; PDF service required: `apply_services`) |
| Stickers | `SaveSticker { name }` (→ `Created { id }`, storage required), `InsertSticker { id, at }` (→ `Effect`) |
| Image → ink | `InsertImageAsInk { bytes, at, max_side, color }` (→ `Effect`, strokes selected), `ConvertImageToInk` (selected image replaced by its strokes, → `Effect`) |
| Page images | `ExportPageImages { format, quality, scale, pages }` (→ `Files`; PNG or JPEG; PDF service required) |
| Thumbnails | `ThumbnailsDue` (→ `Thumbnails { note, pages: [{ index, page, revision }] }`: the shell renders with `CanvasView::begin_thumbnail` — `ThumbnailArea::Note` or `Page(i)` — then returns the note thumbnail via `Command::StoreThumbnail`) |

Replies: `Ok`, `Effect(EffectRecord)` (content changed, new text box, selection menu,
selection changed, selection identifiers and box in the view, image alone selected, crop in
progress, `tap` for `TapTool`), `Created { id }`, `Index { value }`,
`Title { title }`, `Files(Vec<ExportFile>)`, `Thumbnails(ThumbnailsRecord)`,
`Text(TextRecord)` (changed, clipboard to write — text and HTML —, paste requested, link to
open, link popover, open search, end of editing, search occurrences),
`Error { message }`. `Command::Pointer` and `Command::PointerEvent` of `AppCore` also return
`Reply::Effect` (with `open_link` and `text_editing`: the shell focuses its keyboard source),
as does `Command::TapTool` (field `tap`; `Reply::Tap` no longer exists).

Calls: `EditorController::apply` (without storage), `apply_with` (storage: images,
stickers, selected image → ink) and `apply_services` (storage + PDF service: templates,
page images) — `AppCore::dispatch(Command::Edit)` goes through `apply_services`, as does the
desktop shell.

### New variants for the iOS and Web shells

| `Command` (library) | Reply |
|---|---|
| `TemplateCatalog` | `Templates(Vec<TemplateRecord { id, name, category }>)` |
| `TemplatePreview { id, size, landscape, accent, width }` | `File` (PNG) |
| `Stickers` | `Stickers(Vec<StickerRecord { id, name, created, width, height, thumb_png }>)` |
| `RenameSticker { id, name }`, `DeleteSticker { id }`, `SetStickerThumbnail { id, png }` | `Ok` / `Error` |
| `NoteThumbnail { id }` | `File` (saved PNG) or `Error` |
| `StoreThumbnail { handle, png }` | `Ok` (thumbnail rendered by the shell; resets the counter to zero) |
| `TapTool { handle, tool }` | `Effect` (field `tap`) |
| `Edit { handle, cmd }` with `SetTitle`, `Title`, `InsertTemplate`, `SaveSticker`, `InsertSticker`, `InsertImageAsInk`, `ConvertImageToInk`, `ExportPageImages`, `ThumbnailsDue` | see the table above |

`Reply` gains `Files`, `Title`, `Thumbnails`, `Templates`, `Stickers`; `Reply::Tap` is removed.

Shell loop for text: the Text tool opens the session (`text_editing` effect);
the shell keeps an invisible input field positioned on the caret (`TextUi::caret`) as its
keyboard / IME source and sends `TextKey` (non-text keys and shortcuts), `TextInsert` (validated
characters) and `TextPreedit` (composition); the text, caret, selection and composition
are drawn by the canvas. `EditorController::text_keys_apple` chooses the conventions (⌘ or
Ctrl); on macOS, Slint delivers ⌘ as “control”: the shell swaps them.

Rules: selection (lasso, rectangle, select all) takes ink, shapes, image blocks and
text; selecting a member of a group selects the group; a locked item is neither
selectable nor erasable (“Unlock page” restores it); a Z-order change
renumbers the canvas depths. Cropping shows the whole image dimmed outside the
kept area; touching outside the area applies.

## Transcription: wiring a shell

`AppCore::enable_transcribe(controller, stream_dir)`: native
`TranscribeController::native(&store, <cache de l'app>)` — whisper models are **downloaded
on first use** into `<cache>/whisper` (never in the app bundle); Web
`TranscribeController::without_engine(&store)` (server engine, `insert_transcript`). `stream_dir`
= folder of audio streams being written (`<données>/audio-streams`, live fallback).
`Command::Tick` calls `tick` (jobs, downloads, live) and, if captions are
enabled, **starts live at the beginning of capture** (PCM tap `subscribe_pcm(
DEFAULT_TAP_CAPACITY)` of the audio, fallback to the Ogg file if the tap is unavailable) then
stops it at the end, attaching it to the last recording (a later transcription replaces it afterwards).
Variants added for iOS and the Web:

| Command | Reply | Role |
|---|---|---|
| `Transcribe { handle, cmd: TranscribeCommand::Start { recording } }` / `Cancel { recording }` | `Transcribe(Ok)` | after-the-fact transcription of a recording (`"site:compteur"`) |
| `Transcribe { cmd: SetLanguage { code } }` (`auto` or code) / `SetModel { id }` | `Transcribe(Ok \| Error)` | language (default: automatic detection), model |
| `Transcribe { cmd: DownloadModel { id } }` / `CancelDownload { id }` / `DeleteModel { id }` | `Transcribe(Ok)` | resumable download, progress in `models[].progress` |
| `Transcribe { cmd: StartLive { stream_dir } }` / `StopLive { recording }` | `Transcribe(Ok)` | manual live (`stream_dir` empty: the one from `enable_transcribe`); the PCM tap is wired by `AppCore` |
| `Transcribe { cmd: CopyAll }` | `Transcribe(Text)` | text of all the note's transcriptions |
| `Transcribe { cmd: SeekTo { recording, file_ms } }` | `Transcribe(Seek { timeline_ms })` | go to the passage, then `Audio(Seek { ms })` |
| `SetLiveCaptions { enabled }` | `Ok` | live captions during capture (`dowzeNote.transcribe.live`) |
| `TranscriptHits { handle, query }` | `TranscriptHits(Vec<TranscriptHitRecord>)` | matching passages: recording, file ms, **position of the word on the timeline**, text |

View: `AppCore::transcript_record(handle)` → `TranscriptViewRecord` (sections, segments,
`current` = current segment during playback, `live` = stable text + provisional tail,
languages, models with size and progress).

## Meeting audio (microphone + system audio)

`AudioCommand::SetSources { sources }` (0 microphone, 1 system audio, 2 both; remembered),
`SetMix { mic_gain_db, system_gain_db, headphones }` (headphones: no microphone attenuation,
`duck_db` 0; otherwise default attenuation against echo; remembered), `SystemAudioStatus` and
`RequestSystemAudioPermission` (`AudioReply::SystemAudio(SystemAudioRecord)` reply: engine,
permission 0 granted / 1 denied / 2 never requested / 3 unverifiable / 4 unavailable,
`settings_url` of the system setting to open). `AudioRecord` carries `sources`, `mic_level`,
`system_level`, `mix` (gains, headphones, alignment, drift) and `system_audio`. Notice
`errorRecordingNoSystemAudioTitle` when system audio is missing (capture continues with the
microphone alone). On the Web, iPad and iPhone, only the microphone exists (`permission` 4).

## Hooks: transcription and recognition

The cargo features `transcribe` (audio transcription, whisper) and `recognize` (handwriting, OCR, math; graphs with `plot`), outside the default set, carry the modules of the corresponding
agents. The shells read their availability in
`nb_app::features` (`TRANSCRIBE`, `RECOGNIZE`, `MATH`, `AUDIO`, `list()`) and gray out the entries.
`EditCommand::ConvertSelection { target: ConvertTarget::{Text, Latex, Graph} }` already exists and
replies `Error { message: "fonction non disponible" }` until `recognize` brings its
module (test `convert_selection_hook_is_disabled_without_recognize`).

### Recognition and graphs (`recognize`, `plot`)

`recognize` (`nb-recognize`) and `graph` (`nb-plot`) modules, additive, outside the default set:

* `recognize::RecognitionService`: handwriting and math engine provided by the shell
  (`set_backend`: Vision with `recognize-vision`, Windows Ink with `recognize-windows`, TrOCR
  with `recognize-onnx`; `set_math_backend`: Pix2Text MFR with `recognize-onnx`),
  `convert_selection_to_text` / `convert_selection_to_math` (one undo step, ink
  removed, color kept for math), global and per-note language (`RecognizeCommand`,
  `recognize/settings` setting), background indexing (`on_editor` then `pump` at rest:
  one page at a time, words + stroke identifiers sent to `SearchService::set_handwriting`,
  `recognize/index` state), `ocr_page` (pages without a text layer → `SearchService::set_page_text`).
* `recognize::install(service)` hooks the service onto
  `EditCommand::ConvertSelection { target }` (`Created { id }` reply for the block or group).
* `graph`: the graph is a **model entity** (`EntityBody::Graph`, `CreateGraph` /
  `ModifyGraphs` ops): `insert_graph` (“Place”), `graph_spec` + `update_graph` (“Edit”,
  changed fields only), `graph_at`, `GraphCommand` / `apply`; selection, movement,
  duplication and undo like blocks; placement **rotation** respected at render time, at
  hit-testing (`graph_at`, inverse frame) and in PDF export (`nb-pdf`); rendering by `nb-render::graph` with
  `nb-text` labels. `graph_from_selection` / `insert_graph_from_selection`: “Convert → Graph”.
  Additions outside the dedicated modules: an `EntityBody::Graph` branch in
  `EditorController::selectables` and one in `CanvasView::entity_mesh` (`plot` feature).
* OCR: `RecognitionService::set_ocr_backend` (`nb_recognize::backends::default_ocr`: Vision
  on Apple, PP-OCRv5 elsewhere, ocrs as fallback) and `ocr_into_search`. TrOCR only with
  `recognize-trocr-research` (research, never in a release).

* **Models** (`recognize_models`): `ppocr` packs (PP-OCRv5: default OCR outside Apple and
  handwriting fallback, 30 MB, Apache-2.0), `mfr` (Pix2Text MFR: Convert → LaTeX, **120 MB, on
  demand**, MIT), `ocrs` (12 MB); sizes and SHA-256 fingerprints (`nb-recognize/models.sha256`),
  `ModelStore` (application cache folder, state, deletion), `ModelDownloads`
  (`recognize-download` feature: one thread per pack, `.part` resume, verification,
  cancellation; `DOWZE_NOTE_MODELS_SRC` copies a local folder, `DOWZE_NOTE_MODELS_BASE` hosts the
  Dowze Note artifacts). **Never bundled** in the application; TrOCR is never offered.
  `platform_backends`: Vision on Apple (`recognize-vision`), otherwise PP-OCRv5 if its pack is
  ready; Pix2Text if `mfr` is ready (`recognize-onnx`).
* **Background thread** (`recognize_worker`, native): engines built **inside** the
  thread; one task at a time handed over at rest by `RecognitionService::pump_worker` (handwriting of the displayed note,
  then PDF pages and images in queue), results fed by `apply_worker` into the index and
  search. PDF: **text layer** indexed as-is (boxes converted to note-page pt), otherwise OCR of the page rendered at 2 px/pt;
  inserted images: OCR. Already-read pages remembered (`recognize/ocr-done`). `queue_note_ocr` queues
  the PDF backgrounds and images of a note.
* **`RecognitionRuntime`** (native): models folder, downloads, background thread, installed
  service, persistence at rest (10 s); `tick(now, éditeur affiché, recherche, stockage)`
  hooks the engines as soon as a pack arrives. `AppCore::enable_recognition(dossier)` enables it and
  `Command::Tick` runs it.
* **Commands** (all shells, `AppCore::dispatch`):
  * `Command::Recognize { handle, cmd: RecognizeCommand }`: `ConvertToText`, `ConvertToMath`,
    `SetNoteLanguage(Option<tag>)` (with `handle`); `SetDefaultLanguage(tag)`,
    `SetMathConversion(bool)`, `SetIndexing(bool)` (with or without `handle`) → `Created { id }` /
    `Ok` / `Error`;
  * `Command::RecognitionModel { pack, action }` (`ppocr`, `mfr`, `ocrs`; 0 download,
    1 cancel, 2 delete);
  * `Command::RecognitionStatus { handle }` → `Reply::Recognition(RecognitionRecord)`: engine,
    available math and OCR, global and note language, 23 languages (available for the
    engine), settings, indexed / pending / failed pages, pages to read, packs (size, state
    0 absent · 1 downloading · 2 ready · 3 failed, progress, error);
  * `EditCommand::ConvertSelection { target: Text | Latex | Graph }` (unchanged);
  * graphs (`plot` feature): `InsertGraph { spec, page, origin }` → `Created { id }`,
    `UpdateGraph { id, spec }`, `GraphOf { id }` (`None`: the selected graph),
    `PreviewGraph { spec }` (preview without changing anything), `GraphFromSelection` (parameters read from
    the handwriting + proposed position), `RotateGraph { clockwise }` → `EditReply::Graph(GraphRecord)` /
    `Reply::Graph`: parameters (`nb_plot::GraphSpec`, re-exported `nb_app::graph::nb_plot`),
    expression error, preview (SVG paths `M … L …` and colors `0xRRGGBBAA`, graph frame
    in pt), labels, key points (`kind` 0 root · 1 minimum · 2 maximum ·
    3 intersection), proposed position; `EffectRecord::single_graph`.

Tests: `cargo test -p nb-app --features recognize,plot,recognize-download` (fake engines,
no model or network: conversion, graph from handwriting, graph commands, background thread
— handwriting indexed then image read and found by search, nothing read twice —,
catalog and fingerprints, local copy refused on a wrong fingerprint, `dispatch`).

## One replica per device

* **First page**: written at the **local creation** of the note
  (`LibraryController::create_note` → `editor::first_page_ops`), never on open. Opening
  an empty note (created elsewhere, shared, not yet received) writes nothing: two devices
  no longer each add their own page. A still-empty note receives its page at the first content
  (`EditorController::ensure_page`, without an undo entry); only remaining case: two
  devices that both write to the same empty note before having exchanged anything.
* **Multiple views of a note** (panels, windows, two `OpenNote` on the same note): a
  single site per note on the device, that of the first view (or the server replica);
  each view keeps its `EditorController` (view, tool, selection, **viewport-specific
  undo**), and new ops are handed to the other views immediately after each command
  (`take_view_ops` / `receive_from_view`, called by `AppCore::dispatch` and by the desktop
  shell after each action), before any other local op: the site's sequence numbers remain
  contiguous, each op is written and sent only once. `AppCore::views_of(id)` gives the
  handles of a note. Closing a view keeps the note open for synchronization as long as another
  displays it; a replica change (`Resited`) reopens all views on the same site.

## Shared library and pending assets

* `Collection::Shared` (`shared` row of the sidebar, `Command::SelectCollection { id:
  "shared" }`): notes of the `SharedWithMe` spaces created by synchronization; the row
  appears only if there are any. `Collection::from_id` translates row identifiers for all
  shells. `LibraryStore::shared_workspaces` lists these spaces. Title: key
  `library-shared-with-me` (French fallback text while the key is not in the catalog).
* `CanvasView::assets_arrived()`: to be called when missing assets
  (`EditorRecord::missing_assets`) have arrived — re-requests the images from the asset source and
  rebuilds the page backgrounds.
* `TranscribeController::take_finished()`: notes whose after-the-fact transcription has just
  finished (system notification “Transcription finished”).

## Targets and transports

* **wasm32**: `cargo check -p nb-app --target wasm32-unknown-unknown` passes (default
  features). Storage via `store::local::LocalServer` (one `MemStore` per tab): the shell
  fills the store (`replace_store`, IndexedDB load), receives a callback after each
  write (`set_on_write`) and takes back modified rows (`take_changes`, `remark` if the write
  fails); broadcasts between tabs via `set_on_publish` / `deliver`. Thumbnails via
  `begin_thumbnail` + `Readback::try_take` on each frame; PDF backgrounds pumped by
  `PdfService::pump_backgrounds(n)` (e.g. `requestIdleCallback`).
* **Why synchronous storage traits** (decision): controllers read an in-memory store (local
  SQLite, `MemStore`) in microseconds; an `async` interface would weigh down all
  screens with no gain. Slow persistence is already off the path: writer thread on native, change
  queue (`take_changes`) on the Web, transferable as-is to a worker that writes
  IndexedDB. This queue acts as the command queue; no `async` trait is planned.
* **Phase 2 engine commands** (all shells):
  * `Command::SearchLibrary { query, limit }` → `Reply::Search(Vec<SearchHitView>)`; the
    view search (`Search { query }`) also gives `NoteCard::snippets`.
  * `Command::ExportLibrary` → `Reply::File`; `Command::RestoreLibrary { bytes, skip_existing }`
    → `Reply::Restored`.
  * `Command::SyncConfigure { url, token }`, `SyncStatus` → `Reply::Sync(SyncRecord)`,
    `SyncFlush`; `Command::Tick { now_ms }` (≈ 4 times per second) advances
    synchronization (events applied to open notes) and at-rest search;
    `AppCore::set_sync_transport` hooks the transport.
  * `EditCommand::Study*` (`StudyDecks`, `StudyCards`, `StudyCreateDeck`, `StudyRenameDeck`,
    `StudyDeleteDeck`, `StudyAddCard`, `StudyEditCard`, `StudySuspendCard`, `StudyDeleteCard`,
    `StudyImport`, `StudyExportCsv`, `StudyStart`, `StudyReveal`, `StudyRate`, `StudyEnd`) →
    `EditReply::Study(StudyView)` / `Created` / `File`; `EditCommand::ExportText { format }` →
    `File`; `EditCommand::ImportImagesAsPages { files, after }` (via `apply_with`).
  * **Read-only** note (access removed): `EditorController::read_only`; only viewing,
    navigation, copying, search, review and exports remain allowed.
  * Opening a note (`OpenNote`): indexed, subscribed to synchronization; closing:
    ops indexed and pushed; after each command: `flush`, index, `Flush` if ops were
    written.
* **Thumbnails**: the note (on close and every `THUMBNAIL_EVERY_OPS` = 40 ops written:
  `EditorController::thumbnail_due` / `thumbnail_saved`) and each page
  (`ThumbnailArea::Page(i)`, page manager).

## Audio: wiring a shell

A single instance for the whole application: `AppCore::enable_audio(controller)` (or, as on
desktop, an `AudioController` shared by windows). On each frame during capture or
playback (otherwise ≈ 4 times per second): `Command::Tick` (or `AudioController::tick`); the view is
`EditorRecord::audio` / `AppCore::audio_record`; the canvas receives playback via
`AudioController::render_replay(ed, canvas)`. Commands go through
`Command::Audio { handle, cmd }`. Before quitting, deleting a note or switching notes:
`AudioCommand::Guard` (`AppCore` already refuses deletion of the note being recorded and
opening a note while audio is being written).

* **macOS / desktop**: request microphone access **asynchronously** before the first
  recording (`AVCaptureDevice requestAccessForMediaType:`; otherwise cpal blocks on the system prompt);
  `NSMicrophoneUsageDescription` in `Info.plist`.
* **iPad / iPhone (UIKit driven from Rust)**: `UIBackgroundModes` = `audio` (capture continues
  in the background) and `NSMicrophoneUsageDescription` in `Info.plist`; forward `AVAudioSession`
  notifications (`interruptionNotification`, `routeChangeNotification`, microphone muted, background transition) via
  `AudioCommand::Interruption` (→ `handle_interruption`);
  `AudioController::native` (cpal) also works on iOS.
* **Web**: build the service with `WebFactory` (AudioWorklet capture, pure-Rust Opus) and
  `ManualPlayer` (rendering by the WebAudio callback), pass it to `AudioController::new`; **wait
  for `WebMicCapture::open()`** (`getUserMedia` promise) then `WebFactory::provide` before
  `AudioCommand::Record`; store the stream chunks in IndexedDB (recovery after closing
  the tab); changing microphone goes through a new `getUserMedia`.

## Learn and AI: wiring a shell

* **Command**: `Command::Learn { handle, cmd }` (`Reply::Learn(LearnReply)` reply); `handle`
  gives the open note for `StartJob` (text fingerprint, word count) and `InsertResult`.
  View model: `AppCore::learn_record(handle)`; actions: `take_learn_actions()`; toasts:
  `take_learn_notices()`. The `Command::Tick` clock reads responses; `SyncConfigure` also sets
  the AI server.
* **`LearnCommand` variants**: `Refresh`, `StartJob { note_id, kind, length, count,
  difficulty, language }`, `CancelJob`, `LoadStudy`, `InsertResult { kind, force }`, `QuizStart`,
  `QuizAnswer { choice }`, `QuizSkip`, `QuizPrevious`, `QuizNext`, `QuizExplain`, `QuizRestart`,
  `QuizClose`, `ChatOpen { note_id }` (`None` = library), `ChatThreads`, `ChatSelect`,
  `ChatDelete`, `ChatAttach { bytes, name }`, `ChatRemoveAttachment`, `ChatSend { text,
  selection }`, `ChatAnswerTool { tool_call_id, approve }`, `ChatToolResult { tool_call_id, ok,
  text }`, `ChatCancel`, `ChatRetry`, `McpOpen { link }`, `McpAnswer { approve, allow_write }`,
  `McpClose`, `ConnectedApps`, `RevokeApp`, `YoutubeImport { url, language }`, `ConvertOffice {
  note_id, bytes, file_name }`, `ReportAnswer { target: ReportTarget::Chat | Job, id, turn_index,
  reason, comment }`.
* **Reporting a response** (`ReportAnswer`, `POST /v1/ai/reports`): `reason` ∈
  `REPORT_REASONS` (`inaccurate`, `harmful`, `offensive`, `sexual`, `self_harm`, `privacy`,
  `copyright`, `other`; labels `report_reason_label`), optional comment (≤ 1 000
  characters). Chat: `id` = thread (empty: the open thread) and `turn_index` = **`ChatMessageRecord:: turn_index`**,
  the server-side turn index — never the message position in the list (it
  diverges as soon as there are tool turns). Job: `id` = `JobRecord::job_id`. Result in
  `LearnRecord::report` (`ReportState`: `Sending`, `Sent` (201), `AlreadyReported` (200),
  `Failed`: `rate_limited` (429) “Too many reports”, `not_found` (404), `invalid_request`
  (400)) and a toast.
* **Actions** (`LearnAction`): `RunTool` (accepted tool executed by the shell: open the note,
  start recording, open study, then `ChatToolResult`), `OpenUrl` (return from MCP
  consent), `PdfReady` (converted PDF to insert), `NoteCreated` (note created server-side,
  it arrives through synchronization).
* **Web**: implement `LearnTransport` with `fetch` (streaming body for SSE; `EventSource`
  does not send the `Authorization` header) and pass it via `AppCore::learn.set_transport`.
* **Real server**: `scripts/learn-it.sh` creates a disposable database, starts `dowze-note-server` (`unlimited`
  plan, demo provider), creates an account and a note, then runs the ignored test
  `learn::tests::real_server_learn_and_chat` (rights, streaming discussion, threads, jobs and
  `input_too_short` / `transcript_missing` errors).

## Calendar and subscription: wiring a shell (`net`)

The I/O-free calendar and subscription controllers live in `AppCore` (`calendar` and
`billing` fields, created on first use); all shells drive them the same
way, without calling the server themselves.

| Addition | Role |
|---|---|
| `Command::Calendar(CalendarCommand)` (`calendar` feature) | any calendar command → `Reply::Calendar(CalendarReply)` |
| `Command::Billing(BillingCommand)` (`billing` feature) | any subscription command → `Reply::Billing(BillingReply)` |
| `Command::TakeNetRequests` | → `Reply::NetRequests(Vec<NetRequestRecord>)`: pending HTTP requests of both controllers (also `AppCore::take_net_requests()`) |
| `Command::NetResponse { id, status, body, content_type }` | response to a request (`status = 0`: network failure) → `Reply::Calendar` or `Reply::Billing` of the relevant controller |
| `Reply::Calendar(..)`, `Reply::Billing(..)`, `Reply::NetRequests(..)` | replies above |
| `AppCore::calendar_view(now)`, `take_calendar_notices()` | calendar view and notices |
| `AppCore::billing_view(now)` | offer view, **owned notes counted by the core** |
| `AppCore::billing_check(gate)` | access decision; `owned` of `Gate::CreateNotes` / `RestoreNotes` filled by the core |
| `AppCore::owned_note_count()`, `LibraryController::owned_note_count()` | private-space notes, trash included (same rule as the server) |
| `StoreResult::AppStoreTransaction { transaction_id }` | StoreKit 1: `SKPaymentTransaction` identifier; the core calls `POST /v1/billing/apple/transactions` (“Verifying…” during the call) |
| `BillingCommand::RestoreAppleTransactions { transaction_ids }` | StoreKit 1: `restoreCompletedTransactions` → a single `POST /v1/billing/restore` (`apple_transaction_ids`, deduplicated) |

Shell loop:

1. `SyncConfigure { url, token }` also enables the two controllers' server requests (non-empty
   URL). `Command::Billing(SetStore { .. })` declares the store; if it arrives after
   connection, the account token (`appAccountToken` / `obfuscatedAccountId`) is requested then.
2. After each command and on each `Tick`: `TakeNetRequests`. Each `NetRequestRecord` carries
   `method`, `path` (relative to the synchronization URL, with `Authorization: Bearer <jeton>`),
   `body`, `content_type`, and `external` (absolute URL of an ICS feed: no token, at most 5 https redirects,
   20 s, 5 MB).
3. Return each response via `NetResponse`; re-read `calendar_view` / `billing_view`.
4. `Tick` replays the reminder card when due (`ReminderTick`, at most every 30 s): the
   shell no longer has to call it.

The calendar commands that create notes or folders (`NewNoteForEvent`,
`CourseFolder`, `ReminderRecord`, `SyllabusSubmit`, `AddCourse`) go through the library
synchronization like the other commands, and notify `library_changed`.

## Shells' hidden input field (`ime`)

The shells draw the note text with `nb-text` and do not show the system field
the keyboard writes to. **Do not clear this field after each character**: Gboard, Japanese
and Chinese IMEs, the macOS accents menu and dictation return or rewrite the field's content
(“BonjourOnjour”). Keep the field text and a mirror (text, caret), then on each change:

1. `nb_app::ime::ime_diff(ancien, nouveau, ancien_curseur, nouveau_curseur) -> ImeEdit` — ranks
   in **characters**; convert beforehand: `char_index(s, octets)` (Slint, winit, UTF-8) or
   `char_index_utf16(s, unités)` (Android `InputConnection`, iOS `UITextInput`);
2. `EditCommand::TextImeEdit { move_before, delete_before, delete_after, insert, move_after }`
   replays the change around the caret of the field being edited (a pure insertion replaces the
   selection, like typing; an IME composition in progress is committed by the inserted text);
3. clear the field (and the mirror) when the note caret moves otherwise (click, arrows,
   another field) and beyond `ime::MAX_FIELD` (400) characters, at a word boundary.

The difference is as small as possible (common prefix and suffix; prefix bounded by the smaller of the
two carets, so that “aa” → “aaa” inserts at the caret): text outside the changed area is
not rewritten and keeps its styles. `ime::apply` replays an `ImeEdit` on a string
(mirror, tests). Tests: insertion, backspace, correction in the middle of a word, accents menu,
dictation replacing a range, emoji and combining characters, nothing to do; and on the editor
(`text_edit::tests::ime_field_diff_replayed_on_the_note`).

## Localization (`i18n`, `nb-i18n` crate)

API for the shells (`nb_app::i18n`):

```rust
nb_app::i18n::set_locale("fr-CA");          // → "fr" (negotiation: zh-TW → zh-Hant, no → nb, iw → he…)
nb_app::i18n::t("library-untitled-note");   // "Note sans titre"
nb_app::i18n::t_args("relative-minutes-ago", &[("count", 5.into())]);
nb_app::i18n::is_rtl();                     // ar, he
nb_app::i18n::format_date(2026, 11, 13, 5, DateStyle::Long);  // « 13 nov. 2026 » / « Nov 13, 2026 »
nb_app::i18n::format_time(14, 5);           // « 14:05 » / « 2:05 PM »
nb_app::i18n::format_relative(-7_200_000);  // « il y a 2 heures »
nb_app::i18n::format_number(1234.5, 1);     // « 1 234,5 »
```

* Call `set_locale` at launch (system language) then on each change, **before** re-reading
  the views: view-model texts are produced on demand in the current language. Fallback
  chain: requested language → English → French; a missing key returns the key
  itself (visible, never empty). 23 languages; only `fr` and `en` are reviewed, the others are
  machine-translated drafts (header of each `.ftl`).
* **“shell” namespace** (`engine/crates/nb-i18n/locales/shell/<langue>.ftl`, 23 languages, `shell`
  feature of `nb-i18n`, enabled by default): shell-specific texts (today the 676
  keys of the iOS shell: `ios-*`, `auth-*`, `account-*`, `consent-*`, `report-*`…), loaded
  in the same bundle as the core: `nb_app::i18n::t("ios-…")` finds them with the same
  fallback chain. Add one's keys in `shell/fr.ftl` **and** `shell/en.ftl` (shell or
  screen prefix, never a core key), then the 21 other languages; the test
  `shell_catalogs_cover_every_locale_without_overlap` verifies it. `shell_keys`, `shell_coverage`
  for the shells. Weight: ≈ 876 KB of text (≈ 247 KB compressed) in each binary.
* **Runtime catalogs (Web)**: `i18n-runtime` feature of nb-app (→ `nb-i18n/runtime-only`):
  no bundled catalog (wasm module ≈ 414 KB gzip smaller). The shell fetches the
  files and gives them to the core:
  1. `engine/crates/nb-i18n/tools/export-catalogs.sh <dossier servi>` copies `core/<langue>.ftl`,
     `shell/<langue>.ftl` and `manifest.json` (fingerprints for caching);
  2. `let tag = nb_app::i18n::set_locale(navigator_language);` then, for each
     `(langue, espace)` of `nb_app::i18n::needed_catalogs(tag)` (language, `en`, `fr`; `core` and `shell` namespaces),
     `fetch("<dossier>/<espace>/<langue>.ftl")` and
     `nb_app::i18n::add_catalog(langue, espace, &texte)?` (text checked, global language
     reloaded immediately);
  3. `nb_app::i18n::catalog_state()`: `Missing` (nothing loaded: `t` returns the keys, show a
     loading state), `Partial { missing }`, `Ready`; `loaded_catalogs()`,
     `I18n::loaded_locales()`. Change language: `set_locale` then `needed_catalogs` again.
  Without the feature (native, default), nothing changes. In native development with
  `--all-features`, the repository files are read on demand to keep the tests valid.
* The keys are **ours** (`library-*`, `calendar-*`, `billing-*`, `paywall-*`, `ai-*`…),
  in `engine/crates/nb-i18n/locales/<langue>.ftl` (Fluent). The shells may add their own UI strings there with the same screen prefix, in `fr.ftl` **and** `en.ftl`
  (the test `every_key_exists_in_every_locale` reports missing other languages).
* Audio toasts keep their specification keys (`AudioNotice::key`);
  `nb_app::i18n::audio_notice_text(key, args)` gives the text in the current language.

Migration (mechanical, no signature change for the shells):

| Change | To do on the shell side |
|---|---|
| `Collection::title()` returns a localized `String` (previously: `&'static str`); `Collection::title_key()` | nothing if the title is displayed as-is; `.to_string()` unnecessary |
| `ToolKind::label_text()`, `ShapeKind::label_text()` (+ `label_key()`) | replace `label()` (still French) with `label_text()` |
| `TemplateInfo::name_text()`, `category_text()` (+ `name_key()`, `category_key()`) | replace displayed `name` / `category` |
| Messages of `library`, `commands`, `formats`, `pdf`, `ntb`, `images`, `image_export`, `engines`, `study`, `calendar`, `billing` | already localized: nothing to do |
| `SyncStatus::label_text()` (+ `label_key()`); `SyncRecord::label` is now localized | `label()` remains the stable French identifier (Web `data-status` attribute): do not display it |
| Messages of `sync`, `api`, `transcribe`, `recognize` (displayed `ConvertError`), `graph`, `audio` (`notice_text` delegates to `nb_i18n::audio_notice_text`) | already localized: nothing to do |
| `learn.rs` (errors `ai-error-*`, progress `ai-progress-*`, tool approvals and results `ai-approve-*` / `ai-tool-*`, counters `ai-usage-*`, reports `ai-report-*`), `commands.rs` / `editor.rs` (`editor-*`), key points of `graph.rs` (`graph-key-*`) | **localized**: `LearnKind::progress_label()` and `learn::report_reason_label()` now return a `String`; the rest does not change signature |
| Error messages of model downloads (`recognize_models.rs`) | remain in French (log, rarely displayed) |
| Labels drawn **in** page template PDFs | remain French (WinAnsi font) |

Changing language mid-session: `set_locale` then re-read the views (`AppCore` rebuilds them on the next
command). Test `tests/locale_switch.rs` (separate binary, the language being global): Learn error,
editor message and report reason in English then back to French.

Key points of a graph (`graph::record_of`, `GraphRecord::key_points`): one row per
position — coincident points (root of f, root of g, intersection at the origin) are
grouped, `labels` names them by function (“Root of f”, “Intersection f ∩ g”), `color` is
the curve's; `graph::plot` (used by the preview and the canvas) keeps only one coordinate
label per position.

## Tests

```text
CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-app cargo test -p nb-app
CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-app cargo clippy -p nb-app --all-targets
```

93 tests without a window or GPU (default features; plus 1 ignored test against the real server): Learn and AI against the fake server (streaming jobs and insertion in one undo step, flashcards left to synchronization, “Complete my notes” without a transcript, quiz and explanation, exhausted quota, discussion with tools approved or denied, automatic search, threads, attached images, replayed turn conflict, cancellation, MCP consent, connected apps, YouTube, Office conversion, missing server, offline, `Command::Learn`), first page written at creation and not on open (two merged replicas → one page), two views of a note on a replica (one site, ops written once, undo per view), iOS commands (title, templates and preview, stickers, image → ink, page images, thumbnails, touched tool → effect), UI exclusivities, zoom, bounded recents, toolbox
(toggles, color rule, shortcuts, customization, tray), library (folders,
depth, cycles, move, trash, restore, search, sort, favorites, recents,
multi-selection, duplication, preferences persistence), editor (fit opening,
1 s undo grouping, whole and exact eraser, lasso / move / paste, pages,
paper, layouts, zoom, shapes, text, 200-character title, persistence through storage),
`.ntb` round-trip, PDF import → note → PDF export, rich text (layout, bold, size,
text layer, PDF text, editing block geometry in the view), `AppCore` (commands and
notifications, library and folder commands, full event, estimates, margins),
single-thread storage (broadcasts, changes to write), image blocks (insertion, crop, mirror,
undo), tile PDF backgrounds (`Pending` then exact pixels, off-grid fallback), estimated pressure
corrected before pen-up, content margins, editing commands (pointer effect,
Z order, lock, groups, pages, tool settings, images: selection, move, crop,
undo, rotate, mirror, paste at a point; `Command::Edit` round-trip), crop
geometry, image → ink, page templates (including previews), stickers, locale date, tabs and
note switcher, color wheel and eyedropper, focus and presentation (Esc order),
dropped images → note (one page per image), in-canvas text editing (typing,
navigation, IME composition, double click → word, ⌘B, ⌘C, Esc; Markdown, “ / ” menu, ⌘K link,
HTML paste; search across several fields, replace, replace all in one step; table:
Tab, rows, columns; formula; pageless body; same path through `apply`), search
(highlighted snippets on the original text, prefix, filter, at-rest indexing of notes without a
document, at-rest persistence then reload, purge; index tracking editor ops;
⌘F with accents ignored and character ranges, exact options, replacement), synchronization
(disabled without a server, persisted setting, fake transport: `hello`, `welcome` → online, note
reopened, `note.revoked` → read-only applied to the editor, disconnect → offline; pending
ops counted), study cards (decks, cards, session: Good in learning returns,
Easy leaves, reviews persisted and re-read, deletion in one step; CSV import / entry,
3 000 limit without writing, unknown extension, CSV export), formats (escaped Markdown,
RTF, text; images as pages with copied assets, no partial import, one step per image;
archive exported then restored, skipped or copied), audio (synthetic microphone: record,
reservations during capture, stroke timestamped at pen-down with its duration, stop → asset in
storage and op without undo entry, read back from storage; touch an entity or a point
→ seek and playback; playback: future entity dimmed then normal; ±10 s, drag, speed,
voice, equalizer, pause; WAV export; rename, split, reorder, merge, crop, delete,
undo deletion; a single capture in the app, “other note” pill, stop from another note →
recording written into its closed note; interrupted stream recovered at startup by
`AppCore`; refusal to delete the recording note), and all of it through `AppCore::dispatch`.
Also verify the
Web target:
`cargo check -p nb-app --target wasm32-unknown-unknown`.

## Known limits

* Selection: move only (resize / rotate handles not yet wired, although `nb-ink::select` provides them).
* Text: the body (`BODY_TEXT`) is editable only in pageless layout (in paged layout
  it is neither drawn nor edited); no resize handles for text boxes or table columns
  (width follows the model); fixed caret (no blinking); the “ : ” (emoji) menu
  has only `nb-text`'s small built-in table; a formula is edited through its popover (Text tool
  on the formula), not inline.
* Search: PDF text and recognized handwriting are not yet indexed; transcriptions
  are (`transcribe` feature); ⌘F highlights only typed text (audio passages are listed by
  `TranscriptHits`).
* Audio: playback dims ink and shapes, not images or text; an estimation correction arriving
  after pen-up is ignored; system audio capture (meetings) awaits
  phase 5 (`nb-audio`); M4A export contains Opus (no AAC).
* Synchronization: no server or TLS (`ws://` only); REST catch-up
  (`CatchUpViaRest`) and library delta integration await the server's HTTP client
  (phase 3); the replica assigned by the server is not yet adopted as the local site.
* Page images via `nb-render`: paper always drawn (`paper: false` ignored); native
  only (blocking readback) — on the Web, `image_export` (PDF rendering) or
  `begin_thumbnail` + `try_take`.
* Features: `math` (formulas via Typst, ≈ 26 MB of wasm) is separate from `text`; the desktop
  shell enables it, the Web can now take `text` without `math`; the iOS shell must
  add `math` if it wants formulas (otherwise the LaTeX source is displayed as text).
* Image blocks: drawn under the ink (Z order does not bring an image in front of a stroke);
  paste does not copy text boxes (their content lives separately); groups are not
  copied by copy-paste.
* Connectors, stickers, audio recording: phase 2.
* iOS estimates: a correction received after stylus pen-up is not applied.
