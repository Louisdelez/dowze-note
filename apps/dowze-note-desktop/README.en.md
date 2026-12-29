# Dowze Note for desktop (macOS, Windows, Linux)

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

**Slint 1.18** shell (**Skia on wgpu** engine) over `engine/crates/nb-app`, per
`docs/adr/ADR-001-interface.md`. The canvas is `nb-render` (tiles, live layer,
overlays, layouts, thumbnails), drawn into a wgpu texture shared with Slint
(`slint::Image::try_from(wgpu::Texture)`). Original "Dowze Note" design (warm paper neutrals,
teal accent), Lucide icons (ISC, `assets/icons/LICENSE-lucide.txt`).

Standalone cargo workspace; depends on engine crates by path.

## Run

```sh
cd ~/Desktop/Notability-Rust/apps/dowze-note-desktop
export CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-app
cargo run --release                         # SQLite database: ~/Library/Application Support/Dowze Note/dowze-note.sqlite
cargo run --release -- --memory --demo      # in-memory demo library
cargo run --release -- --db /tmp/essai.sqlite
cargo run --release -- --shots /tmp/captures   # scripted screen walkthrough, PNG captures
cargo run --release -- --exit-after-first-frame
DOWZE_NOTE_RENDERER=femtovg-wgpu cargo run       # another Slint engine (comparison)
DOWZE_NOTE_AUDIO_SYNTHETIC=1 cargo run          # audio without microphone (synthetic voice, manual player)
```

First launch: `skia-bindings` downloads the precompiled Skia binaries.

### pdfium

Native PDF rendering uses pdfium (dynamic library); without it, `nb-pdf` falls back to
hayro (100% Rust). Search, in order:

1. `PDFIUM_DYNAMIC_LIB_PATH` variable (file or folder);
2. `DowzeNote.app/Contents/Frameworks/libpdfium.dylib` (macOS bundle: copy the library into
   `Contents/Frameworks` and sign it with the application); next to `dowze-note.exe` on Windows
   (`pdfium.dll`); `lib/libpdfium.so` next to the executable on Linux;
3. in development: `engine/crates/nb-pdf/vendor/pdfium/mac-x64/lib` (set automatically
   by `main.rs` if it exists).

Other platforms fetch pdfium with `engine/crates/nb-pdf/scripts/fetch-pdfium.sh`
(CI job `dowze-note-desktop`).

## P0 screens

| Screen (spec) | Implemented | Gaps |
|---|---|---|
| 04 Library | sidebar (collections, separators, subjects, nested folders, counts, persisted expansion, new folder in immediate rename mode, double-click = rename), grid / list, sort (name, modified, created, order), search (folders then notes, 5 recent searches), favorites, recent (10), uncategorized, recently deleted (days left, restore, purge, empty), drag a note (or the selection) onto a folder, drag a folder before / into / after another, multiple selection (duplicate, favorite, move, export, delete, select all), "New" (right-click: note, whiteboard, note from a template, import), **hover menu** ("⋯" button after 400 ms; right-click still works), **files dropped** on the window imported (PDF, `.ntb`; images form a note, one page per image) | no shared libraries (phase 3); no Chat tab |
| 05 Note menu | open, new window, rename, duplicate, favorite, move to…, export (PDF, .ntb), delete / permanently delete | no cover or version history (phases 2–3) |
| 06 Folder menu | rename, edit (14 × 5 palette or emoji, one replaces the other), insert a folder / subject (≤ 6 levels), delete with recursive count | no lock (iCloud), no folder sorting |
| 08 New note | ⌘N, button, whiteboard; paper and default format from settings; optional dated title | no paper bar at the bottom of the empty note |
| 10 Editor | back, editable title (200 chars), undo / redo, page manager, shared view of two notes, ⋯ options, render statistics, page navigator (2.5 s), zoom bar (steps, menu, ⌘+ ⌘− ⌘0, ⌘ + scroll wheel), scrolling (wheel, arrow keys 50 px, Page↑/↓), paginated / pageless / whiteboard layouts with confirmation and toast, "outside pages" banner, canvas context menu (paste, undo, redo, zoom, select all, delete page) | search within note, print, focus mode, timer: not done |
| 11 Toolbox | movable (handle) and docked top / bottom / left / right, tools from the iPad spec, favorite styles tray, customization (drag to reorder, duplicate, hide / show again, OK / Cancel), shortcuts ⌘1…⌘9 and letters, ruler / magnifier toggle, **"other tools" chevron** when the bar does not fit (narrow window, side docking), hidden in focus mode | — |
| 12 Pen / highlighter popover | styles (pressure, fixed, dashes, dots), 7 recent colors, compact 16 palette, 14 × 5 grid, HEX, 14 steps, stabilization (4 levels), preview, "Add to tray"; rule "pen only if the pen is active, otherwise highlighter"; **color wheel** (hue / saturation + brightness, a Dowze Note original design) and **eyedropper** (click in the page: pixel read back on the GPU) | — |
| 13 Eraser | whole stroke (pale preview) or exact partial, 12 sizes | no "eraser: auto-return" |
| 14 Selection | freeform or rectangle lasso (ink, shapes, images, text, graphs), move (one step), bar: cut, copy, duplicate, delete, group / ungroup, bring to front / send to back, lock (right-click on the page: unlock), recolor; **Convert**: to text, to LaTeX (Pix2Text model downloaded on demand, 120 MB, dialog with progress), to graph (prefilled editor) | no resize handles / free rotation (quarter turn for images and graphs) |
| 37 Graph editor | Insert ▸ Graph… or Convert to graph: two functions, automatic or imposed bounds, π graduations, grid, notable points, curves only, axis labels, live preview (`nb-plot` plot), "Place"; selected graph: Edit, Rotate | no table of values |
| 15 Shapes | line, rectangle, ellipse, triangle, star, diamond, polygon 5–8, arrow (not remembered), fill, draw then hold → perfect shape | no connectors |
| 16 Text | Text tool → text box; **rich text while editing**: text, cursor, selection and IME composition drawn by `nb-text` in the canvas (an invisible Slint field placed at the cursor only serves as keyboard / IME source); double / triple click → word / paragraph; formatting bar (bold, italic, underline, strikethrough, link, lists, checkboxes, sizes, colors, selection state); Markdown (`#`, `-`, `1.`, `[]`…); "/" menu at the cursor (arrows, Enter); links (⌘K or 🔗, ⌘ + click to open — http, https, mailto only); system clipboard text + HTML; **find / replace** in the note (⌘F: highlighted occurrences, next / previous, replace, replace all, case, whole word); **tables** (Insert ▸ Table…, Tab between cells, rows / columns / header from the bar); **formulas** (Insert ▸ Formula…, LaTeX source with live preview on the page, Typst); **note body** in pageless layout (full width, at the top of the column) | no resize handles for boxes and columns; cursor without blinking; body not editable in paginated layout; emoji: small built-in table |
| 19 Note options | paper and format (page or all), layouts, export, settings | no note info or sharing |
| 04 Search (library) | **full text via `nb-search`** (titles, typed text, body, tables; accents and case ignored, prefix, typos), notes ranked by relevance, **highlighted excerpt** under each note (source "Text", "PDF"…), opening a found note reuses the query in ⌘F (terms highlighted, first occurrence shown); index kept up to date on every change (local or from another window), persisted at rest, unindexed notes processed at rest | PDF text, handwriting and transcriptions not yet extracted |
| 51 Study cards | "Cards" button in the bar: deck panel (new / learning / to review), deck cards (add, delete), **review session** (front, "Show answer", Again / Hard / Good / Easy with the due date of each button, progress), **import** TXT / CSV / Anki `.apkg` (3,000-card limit), **CSV export** | no inline editing of a card or handwritten cards |
| 22 / 54 Synchronization | **indicator** in the bar ("Local" while no server; online, offline, pending changes), Settings ▸ **Synchronization** (server address, token, status, pending ops, present peers, last error; **disabled by default**), **read-only banner** if access to the note is revoked | server to come (phase 3), `ws://` only |
| 21 Export, print | PDF (krilla, vector PDF pages, real text, images), `.ntb`, **Markdown, RTF, plain text** (text layer, `nb-ntb`), **pages as PNG / JPEG images** rendered by `nb-render` (hook `PageRenderer`, open note; otherwise rendering of the exported PDF), **images imported as pages** (Import… or Insert: one page per image), **library archive** (File or Settings ▸ Library: export / restore), **printing** ⌘P (macOS: native PDFKit print panel; Windows: "print" verb; Linux: viewer) | Dowze Note-specific print settings (pages, annotations): not available |
| 09 Templates | catalog of 12 templates **drawn by Dowze Note** (week, day, tasks, month, Cornell, timeline, staff paper, tablature, graph paper, dots, hexagons, storyboard), portrait / landscape, rendered previews; new note from a template, page from a template (Insert) | no user-imported templates |
| 17 Insertion | Insert: PDF, blank page, image, **image into ink** (photo or scan vectorized into strokes), **page from a template**, **sticker**; selected image → "Convert to ink"; selection → "Save as sticker" (rendered thumbnail, persisted notebook) | — |
| 26 Audio | **a single audio service** (nb-audio via nb-app) shared by the windows; top bar: Play / Pause, **timeline** (one segment per recording, "Recording N" bubble, drag, accessible value "pos of total"), **Record** / Stop with timer and VU meter (4 bars), pause / resume; "Recordings" panel: −10 s / +10 s, speeds 0.7× to 2×, voice amplification, 5-band equalizer, microphone, list (play, rename on double-click, move up / down, trim start / end, split at position, delete, merge, export OGG / WAV / M4A); 3-2-1 countdown curtain; "Recording in progress in ‘title’" pill with return to the note; **synchronized playback** on the canvas (future ink dimmed or hidden, in-progress stroke revealed); Hand tool: touch ink → playback at the moment it was written; ⌘R, Space, ⌘⇧← / ⌘⇧→; New note with recording (⌘N, library button), Microphone tool; incident toasts (spec keys); closing the last window during a recording → confirmation, writing in progress → refusal; deleting the note that is recording refused; interrupted streams recovered at startup; macOS: **microphone permission requested asynchronously** before the first recording | playback has no effect on images and text; Windows / Linux: cpal capture not verified here |
| 26 Meeting audio | **sources** microphone / computer sound / both (button next to Record, panel, Settings ▸ Audio and transcription; remembered); **two VU meters** (microphone, computer) in the bar and the panel during capture; mixing: microphone / computer gains, "I'm using headphones" (no microphone attenuation; otherwise attenuation against echo); **system sound permission** (granted, denied, never requested, unverifiable, unavailable) with "Allow" and "Open System Settings" (exact macOS settings pane); prompt when choosing a system source; toast `errorRecordingNoSystemAudioTitle` (capture continues on the microphone) | actual permission and Core Audio capture not verified here (session without display or sound) |
| 27 Transcription | **whisper.cpp on-device** (`transcribe` function of nb-app); Transcription tab of the audio panel: one section per recording (Transcribe / Cancel / Retry, state and progress, detected language), **timestamped segments followed during playback** (current segment highlighted), click → playback at that point, search in transcriptions (click → found word), copy all; **live subtitles** on the canvas during recording (PCM tap of the audio, ≈ 13 ms; Ogg file as fallback), text attached to the new recording then replaced by the transcription afterward; **models dialog** (size, fast / balanced / accurate, download with progress, resume, delete) — models downloaded on first use into `<cache>/Dowze Note/whisper`, **never in the package**; **language** (automatic detection by default, 100 languages); note opened from a search whose terms are in a transcription → playback positioned on the word | the current segment is not automatically recentered in the list; speakers not distinguished |
| 39 Multiple notes | **tabs** of open notes (close, switch, 12 at most), **note picker** ⌘K (recent, filter, open here / on the right), shared view (swap, divider), multiple synchronized windows | no reordering tabs with the mouse; no top / bottom orientation |
| 47 Presentation | presentation window (full screen on a second monitor if there is one, otherwise a movable window): the page without bars, ink and **laser** live; mirroring of the left note (the second stays private) or of the right one; Escape stops | "one page at a time" view not done |
| Focus mode | ⌘. or button: bars, tabs and toolbox hidden; Escape or the pill to exit | — |
| 32 Images | Insert → Image… (PNG, JPEG, GIF, WebP): image block at the center of the view; image alone selected: **crop** (whole image dimmed, eight handles, Done / Reset / Cancel, touch outside the area = apply), rotate by a quarter turn, horizontal / vertical mirror | no drag-and-drop of image files |
| 23 Page manager | rotate a page (content follows), thumbnails **rendered from the content** (ink, shapes, text, images, PDF backgrounds; redone at most every 800 ms when the note changes), go to page, add, duplicate, delete, move up / down, bookmark | no drag-and-drop of pages |
| 41 Settings | appearance (theme), editor (shapes, prediction, mouse, stabilization, paper, format, dated title), library (view, sort), recently deleted, about (`AboutSlint`, license condition) | account, plans, connections: phases 3 and 6 |
| 46 Desktop shell | native menu bar (File: new note with recording ⌘N, new note, new window ⇧⌘N, import ⌘O, export ⌘E, print ⌘P, settings ⌘,, close ⌘W; Edit; View; Help), multiple windows synchronized by the storage server; View: switch note ⌘K, focus mode ⌘., present; Windows: **Ctrl+Y** redoes (in addition to Ctrl+Shift+Z) | Windows: Settings and Quit in File; menu bar, updates: phase 5 |
| 49 Calendar | "Upcoming" block (day, pagination, badges, bells, Join, Start / Open / Record), empty states, Google / Microsoft connection (browser + `dowze-note://calendar-connected`), ICS link (read by the server or by the client), "I don't have a calendar", manually added event, "Update events", courses and exams, reminder card (foreground window + notification, meeting recording), today's meetings in the icon menu | `notify calendar_changed` not relayed by nb-sync (polling every 10 min) |
| 43 Subscription | Settings ▸ Subscription (plan, due date, gauges, Stripe portal, code, trial, refresh), upsell sheet at gates (notes, trash, discussion, Learn, YouTube, live), Stripe payment in the browser + `dowze-note://billing/success`, activation, "Welcome to …" | no full plan comparison (website Pricing page); gates applied only with an account; card import not verified before reading the file (limit already applied by the import) |
| 50 Syllabus import | PDF / text file, server analysis, failures (retry, import as note), editable review (name, sessions, dates to include), "Add course" (course folder) | no "Report a problem" |
| 54 Errors | error modal (import, export, open), toasts | network banners: phase 3 |

## AI: Study, Discussion, AI apps (screens 24, 25, 28, 53)

Logic in `nb-app` (`learn`), interface in `ui/learn.slint` and `src/learn_ui.rs`.

| Screen | Implemented | Gaps |
|---|---|---|
| 24 Study | ✦ "Study (AI)" button in the bar (and View ▸ Study): summary (short / medium / long, streaming, key points, to-dos, insert in one undo step, copy as Markdown), quiz (creation, session, true / false, "Explain to me", score, restart), generated flashcards (written by the server into the note's decks, arrive via synchronization; "Open study cards"), usage badge, errors (no server, offline, content too short, insufficient context, quota, plan) | no full-screen mode, matching or true / false; no outline of large PDFs |
| 25 Discussion | note panel ("This note" / "Whole library") and library panel: threads (list, resume, delete), streaming response, search in notes, cited sources, tool authorization cards (open a note, start a recording, open Study executed by the app; read / create a note by the server), 4 attached images, stop, resend, quota blocking | no thread renaming or drag-and-drop of images onto the composer; no thumbs |
| 28 Complete my notes | Study panel card and Options ▸ "Complete my notes (AI)": explicit error without transcription, insertion refused if the note has changed ("Insert anyway") | no discovery card or "applied" toast with Cancel (⌘Z undoes) |
| 53 MCP consent | link `dowze-note://mcp-consent?request_id=…` (launch argument or Settings ▸ AI and AI apps): window "Connect … to Dowze Note", fixed permissions, optional write access, opening the return address; connected apps and revocation in settings | the app name comes from the link (`client=`), otherwise "An AI application" |
| Import | File ▸ "Import a YouTube video…" (if the plan allows) and "Convert an Office document (server)…" (if `GET /v1/conversions/capabilities` says so); the converted PDF is inserted into the open note | — |

AI features remain grayed out or explained as long as Settings ▸ Synchronization does not indicate a
server.

## Editing commands

Editor actions (tools, styles, selection, pages, paper, layout, images, zoom,
undo) go through `EditorController::apply(EditCommand)` from `nb-app` — the same path as
`AppCore::dispatch(Command::Edit { .. })` in the Web and iPad shells (`edit()` and `style()` in
`src/window.rs`); text (`src/text_ui.rs`) goes through the `Text*`, `Find*`,
`InsertTable`, `TableOp`, `InsertMath`, `SetMathLatex` commands. The `assets/icons/dowze-note-*.svg` icons (lock, crop, rotate, mirrors,
group, order) are original Dowze Note drawings; the others come from Lucide (ISC).

## Input

* Positions arrive through the page's `TouchArea` (Slint); **pressure, tilt and
  pointer type** come from an `NSEvent` monitor (objc2) installed before winit
  (`src/input.rs`), because Slint's `PointerEvent` does not carry them.
* Windows: `WM_POINTER` (subclassing of the winit window, `src/input.rs`) provides pressure,
  tilt and eraser button; verified at compile time only (no Windows machine here).
  Linux: mouse only.
* **Eraser button** of the stylus (or barrel button): erases for the duration of one stroke, the tool returns
  afterward.
* **Trackpad pinch** (macOS, `NSEventTypeMagnify`): zoom around the pointer, in the
  hovered panel; ⌘ + scroll wheel also zooms.
* Library dates in local time (offset read at startup).

## Captures

`cargo run -- --shots <dossier>` fills a demo library and records 54
screens. The reference captures of this phase are in `captures/`:

| File | Screen |
|---|---|
| `01-bibliotheque.png` | library, grid, sidebar (separator, subjects, nested folders) |
| `02-liste-selection.png` | list view, multiple selection and action bar |
| `03-modifier-dossier.png` | edit a folder (14 × 5 palette / emoji) |
| `04-supprimees.png` | recently deleted (days left, restore, empty) |
| `05-reglages.png` | settings |
| `06-editeur.png` | editor, ink, highlighter under ink, image block, toolbox |
| `06b-rognage.png` | image cropping: whole image dimmed, handles, action bar |
| `07-popover-stylo.png` | pen popover (styles, recent colors, palette, HEX, thicknesses, stabilization) |
| `08-popover-gomme.png` | eraser popover |
| `09-formes.png` | shapes (ellipse, star) and tray |
| `10-selection.png` | lasso, handles, selection bar (group, order, lock, colors) |
| `11-gestionnaire-pages.png` | page manager: thumbnails rendered from content, bookmark, squared A4 |
| `12-papier.png` | paper choice |
| `13-personnaliser.png` | toolbox customization |
| `14-zoom.png` | 200% zoom and steps menu |
| `15-texte.png` | text box **being edited**: rich text (20 pt, bold blue, link), selection drawn by the canvas, formatting bar (bold state) |
| `15a-texte-menu.png` | "/" menu open at the cursor, active line |
| `15b-texte-riche.png` | same box outside editing |
| `16-vue-partagee-sombre.png` | shared view of two notes, dark theme |
| `17-tableau-blanc.png` | whiteboard layout |
| `18-a-propos.png` | about (`AboutSlint`) |
| `19-bibliotheque-vignettes.png` | rendered thumbnails of notes opened during the walkthrough |
| `20-menu-survol.png` | "⋯" button of a card after 400 ms of hover |
| `21-onglets-selecteur.png` | tabs of open notes and filtered note picker (⌘K) |
| `22-concentration.png` | focus mode (bars and toolbox hidden) |
| `23-roue-chromatique.png` | pen popover: color wheel, brightness, eyedropper |
| `24-autres-outils.png` | toolbox docked left, "other tools" chevron open |
| `25-modeles.png` | catalog of page templates (rendered previews) |
| `26-page-modele.png` | Cornell page added from the template |
| `27-autocollants.png` | sticker saved from a selection, sticker picker |
| `28-image-en-encre.png` | image vectorized into ink strokes |
| `29-presentation-presentateur.png` | presenter: laser in progress, Present button active |
| `30-presentation-ecran.png` | presentation window (external screen): the page and the laser |
| `31-recherche.png` | find / replace: occurrences highlighted in two areas, current one in orange |
| `32-tableau.png` | 3 × 3 table being edited (header, Tab), bar with table operations |
| `33-formule.png` | LaTeX formula (Typst) and its editing popover with live preview |
| `34-corps-sans-pages.png` | note body in pageless layout: Markdown title, paragraph, bullet, cursor |
| `35-recherche-extraits.png` | full-text search (`nb-search`): note found by its body, excerpt with the term highlighted |
| `36-reglages-synchro.png` | Settings ▸ Synchronization: disabled by default, address, token, pending ops |
| `37-cartes-paquet.png` | study cards panel: deck, counters, cards, add |
| `38-revision.png` | review session: front / back, buttons with the due date of each |
| `39-export-formats.png` | Export: PDF, `.ntb`, images, and Markdown / RTF / plain text |
| `40-export-page-nb-render.png` | page exported as PNG by `nb-render` (`PageRenderer` hook of `nb-ntb`) |
| `41-audio-enregistrement.png` | meeting recording in progress (synthetic microphone + computer sound): timer, two VU meters, live subtitles; ink written during the capture |
| `41b-audio-sources-vumetres.png` | panel during capture: sources, system sound permission, microphone / computer VU meters, gains, headphones |
| `42-audio-panneau-relecture.png` | playback in the middle of the recording: timeline, "Recordings" panel (jumps, speed, voice, equalizer, microphone, list); ink written later is dimmed |
| `43-audio-relecture-masquee.png` | playback "future ink hidden": only ink already written at the playback instant is visible |
| `44-audio-transcription.png` | Transcription tab: language, model, subtitles, search, timestamped segments with the segment being played highlighted (capture demo engine) |
| `44b-modeles-transcription.png` | models dialog: size, status, one download in progress (progress simulated in the capture) |
| `44c-reglages-audio.png` | Settings ▸ Audio and transcription: sources, permission, mixing, language, models |
| `45-selection-conversions.png` | selection menu: "Convert to text", "Convert to LaTeX", "Convert to graph" (`recognize` feature active; grayed out with a help tooltip when it is absent) |
| `46-ia-etude.png` | Study (AI) panel: summary (length, key points, to-dos, insert, copy), quiz ready, flashcards added by the server (synchronization), "Complete my notes", usage badge — fake local server |
| `47-ia-quiz.png` | quiz: wrong answer marked, correct answer checked, explanation and "Explain to me" |
| `48-ia-discussion.png` | discussion about the note: streaming response with cited source, `open_note` tool awaiting approval (Deny / Allow) |
| `49-ia-consentement-mcp.png` | AI app consent (link `dowze-note://mcp-consent`): fixed permissions, "unverified" warning, optional write access |
| `50-ia-quota-epuise.png` | AI quota exhausted: red badge and error card "AI usage limit reached" |
| `51-ia-youtube.png` | YouTube video import: note created by the server, arrived via synchronization |
| `52-partagees-avec-moi.png` | library: "Shared with me" collection (notes from other accounts received via synchronization) |
| `53-asset-manquant.png` | image block whose image is not downloaded yet: dashed frame "Downloading the image…" |
| `54-reglages-systeme.png` | Settings ▸ System: launch at login, menu bar icon, stay awake, update channel and search |
| `55-a-venir.png` | library: calendar "Upcoming" block (displayed day, current meeting, course, deadline, bells, actions) |
| `56-carte-rappel.png` | reminder card before a meeting (small always-on-top window): Record, Join, don't notify again |
| `57-cours-examens.png` | Courses and exams: course sessions, exam, course folder, new course, syllabus import |
| `58-mettre-a-jour-evenements.png` | "Update events": series by section, switches, bells, manually added events |
| `59-syllabus-relecture.png` | syllabus import: editable review (course name, sessions, dates to include) before "Add course" |
| `60-connecter-calendrier.png` | calendar connection: Google, Microsoft (via the server), ICS link, "I don't have a calendar" |
| `61-incitation-limite-notes.png` | note-limit upsell sheet: Monthly / Annual, three plans, catalog prices |
| `62-abonnement-gratuit.png` | Settings ▸ Subscription, free plan: note limit reached, AI usage, "Upgrade to a higher plan" card |
| `63-activation-paiement.png` | Stripe Checkout return: subscription activation |
| `64-bienvenue-abonnement.png` | "Welcome to Study" confirmation with renewal date |
| `65-abonnement-actif.png` | Settings ▸ Subscription, paid plan: renewal, AI usage, "Manage subscription" |
| `66-convertir-texte.png` | handwriting converted to a text box (demo engine) |
| `67-telechargement-modele-latex.png` | Convert to LaTeX without a model: Pix2Text MFR download dialog (size, progress simulated by the script) |
| `68-convertir-latex.png` | formula converted to a LaTeX block (demo math engine) |
| `69-editeur-graphe.png` | graph editor: sin x and x/2, π graduations, preview, notable points |
| `70-graphe-pivote.png` | graph placed, rotated by a quarter turn, selected (Edit, Rotate) |
| `71-reglages-reconnaissance.png` | Settings ▸ Handwriting and recognition: global and note language, math, indexing, models |

The captures use FemtoVG: with Skia, `Window::take_snapshot` does not render imported wgpu
textures (the page comes out empty), whereas on-screen display uses the same
texture. Demo notes never opened do not yet have a thumbnail: it is
produced on the GPU when the note closes and every 40 ops written during editing.

## System services (`crates/dowze-note-sys`, `src/sys_ui.rs`)

* **Startup order** (`main.rs`): Velopack hooks first → single instance (a second
  launch forwards its arguments — `dowze-note://note/…` notes, links, `.ntb` / `.pdf` files —
  then exits) → `BackendSelector::select()` → storage → `sys_ui::install` (a single
  `EventSink`, relayed by `slint::invoke_from_event_loop` to `sys_ui::on_sys_event`;
  Finder open handler on macOS; notifications; updates) → window (except
  launch at login with the icon) → what the command line requested.
* **Icon** (menu bar / notification area), created once the loop is running: open,
  new note, start / stop recording (actual audio state), new window,
  today's meetings (`sys_ui::set_meetings`, fed by the calendar), settings, updates,
  quit (closes the windows, the app keeps running) / quit completely. With the icon, closing the
  last window does not quit the app.
* **Stay awake**: `KeepAwake` guard held while a recording is running (setting).
* **Notifications**: "Transcription complete" ("Open note" button) at the end of a
  post-hoc transcription; "The meeting is starting" (Record, Open note) with the calendar reminder card.
* **`dowze-note://` links**: a single dispatcher, `sys_ui::open_link` — `calendar-connected`,
  `billing/success` and `billing/cancel` (Stripe Checkout return → `StripeReturned`), `mcp-consent`
  (AI apps). `scripts/bundle-macos.sh` declares the scheme (`CFBundleURLTypes`).
* **Settings ▸ System**: launch at login (with a redirect to System Settings if
  macOS requires approval), icon, stay awake, update channel (stable / beta),
  "Check for updates", "Restart to update" (refused during a
  recording). Feed: `DOWZE_NOTE_UPDATE_FEED` or setting `dowzeNote.sys.update_feed`.
* **Disabled** for `--shots`, `--memory`, `--db`, `--exit-after-first-frame` and with
  `DOWZE_NOTE_NO_SYSTEM_SERVICES=1` (no single instance or icon during tests).

## Recognition and graphs (`src/recognize_ui.rs`, `ui/recognize.slint`; screens 14, 37)

* **Engines**: Vision on macOS (handwriting and OCR, `recognize-vision` feature on this target);
  elsewhere PP-OCRv5 as soon as its package is downloaded; math via Pix2Text MFR (120 MB,
  downloaded **on demand** when converting a formula). Models in
  `<cache>/Dowze Note/models`, **never** in `DowzeNote.app`; `DOWZE_NOTE_MODELS_SRC=<engine/models>` copies
  the models from `fetch-models.sh` instead of downloading them; `DOWZE_NOTE_MODELS_BASE` designates
  the hosting of the PP-OCRv5 artifacts (to be provided by the owner). TrOCR is not enabled.
* **Background**: recognition thread (one task at a time, at rest): handwriting of the displayed note
  indexed in search (words + strokes), PDF pages (text layer, otherwise OCR) and inserted
  images read and indexed.
* **Settings ▸ Handwriting and recognition**: global language, open note language (also via
  Note options ▸ Handwriting language…), math conversion, indexing, index
  status, model packages (download, cancel, delete).
* Captures: demo engines (`DemoHand`, `DemoMath`), no model or network.

## Calendar and meetings (`src/calendar_ui.rs`, `ui/calendar.slint`; screens 49, 50, 46 §4.4)

`calendar` function of nb-app (`CalendarController`, no I/O). The shell:

* **executes the controller's requests** (`take_requests`) on threads with `ureq` (rustls):
  path relative to the synchronization address with `Authorization: Bearer <jeton>`, or absolute
  URL of an ICS feed read by the client (`external`: no token, 5 redirects, 20 s, 5 MB);
  the response returns via `HttpResponse` (status 0 = network failure). Without a server address, the
  calendar stays local (manually added events, courses, already imported syllabi);
* **"Upcoming" block** at the top of "All notes": displayed day (‹ Today ›, 14 days),
  "In progress" / "Soon" badge, bell per series, "Join", main action
  ("Start a note", "Open note", "Record" for a meeting), empty states
  (connect, no calendar, no events, reconnect, failure), ⋯ menu (sync,
  update events, courses and exams, add an event, import a syllabus,
  connect);
* **connection**: Google / Microsoft open the authorization address in the browser; the
  `dowze-note://calendar-connected…` return (scheme declared by `scripts/bundle-macos.sh`, single
  instance of dowze-note-sys) arrives as `OAuthReturned`; ICS link, "I don't have a calendar";
* **courses and exams**, **"Update events"** (switches saved at once,
  bells), **syllabus import** (PDF / text → server analysis → editable review:
  name, sessions, dates to include → "Add course"; failures with Retry or "Import the
  document as a note");
* **reminder card**: small `always-on-top` window at the top right, also sent as a
  system notification (`sys_ui::notify_meeting`); "Record" opens or creates the event's
  note and starts meeting recording (microphone + computer sound); today's
  meetings go to the icon menu (`sys_ui::set_meetings`), which opens their note;
* **wake-ups**: `ReminderTick` at `next_wake_ms`, polling every 10 min when a server is
  configured, view refreshed every minute.

Limitation: nb-sync still ignores the server's `notify` messages (`client.rs`, `Message::Notify`);
`calendar_ui::server_notify` is ready for `calendar_changed`, periodic polling replaces it
in the meantime.

## Subscription (`src/billing_ui.rs`, `ui/billing.slint`; screen 43)

`billing` function of nb-app (`BillingController`, no I/O; `Stripe` store). The shell:

* **executes the controller's requests** on threads (`ureq`, HTTP address derived from the
  synchronization one — `wss://…/v1/sync` → `https://…` — with its token) and reads the
  `GET /v1/billing/plans` catalog to display prices (otherwise "Price shown at payment");
* **plan gates** (`billing_ui::allow`, `BillingController::check` decision) before: new
  note, import (files, drag-and-drop), duplication, restore from trash, sending
  a discussion message, Learn generation (summaries → `ai_summaries`, quiz / cards / cloze texts
  → `ai_study` + `ai_actions`, "Complete my notes" → `ai_realtime_notes`), YouTube
  import, live transcription (once per recording). A server refusal
  (`quota_exceeded`, `capability_required`, `note_limit_reached`) opens the same sheet
  (`from_error`); AI error cards have a "View plans" button. **Without an account**
  (no server), no gate is applied: Dowze Note remains unlimited on the device;
* **upsell sheet** (Dowze Note original design): title and text according to the prompt (note
  limit, blocked restore, missing feature, monthly or lifetime quota, history, cards),
  Monthly / Annual toggle, three cards (Notes, Study — recommended —, Study Max) with
  "Choose …" → `BeginPurchase`; organization: "contact your administrator" instead
  of purchase;
* **payment**: the Checkout URL (`OpenUrl`) opens in the browser; the
  `dowze-note://billing/success…` (or `…/cancel`) return goes through `sys_ui::open_link` →
  `StripeReturned`; "Activating your subscription…" modal with entitlement refresh every
  3 s ("still in progress" after 20 s, Refresh / Close), then "Welcome to …"
  (text per plan, renewal date, "Get started"); failures as notices (`purchase-error-*`
  keys);
* **Settings ▸ Subscription**: current plan (name, description, due date or trial, failed payment
  in red), "Note limit" and "AI usage" gauges (renewal),
  "Manage subscription" (Stripe portal via `Manage` → `OpenUrl`) or "managed by Apple / Google /
  your organization", "Upgrade to a higher plan" card, gift code (`RedeemCode`),
  "Try for free" (`StartTrial`), "Refresh my entitlements" (`Refresh`, serves as
  "Restore" on desktop), frequently asked questions;
* **texts**: `billing-*`, `paywall-*`, `purchase-*` keys from the core and `desktop-billing-*` from the
  shells catalog (`nb-i18n/locales/shell/{fr,en}.ftl`).

## Synchronization: what the shell shows

* **Duplicating** a synchronized note: copy made by the server (the copy arrives via the
  library, "The copy is arriving…" toast); other notes are copied locally.
* **Assets not yet downloaded** (`missing_assets` from the synchronization service, checked
  every second): dashed frame "Downloading the image…" on image blocks, "Loading the page…"
  veil on PDF pages, "Downloading the recording…" in the
  audio panel; on arrival, PDF backgrounds and images are reloaded
  (`CanvasView::assets_arrived`).
* **"Shared with me"** in the sidebar as soon as a note from another account is there.

## Control theme

The controls are Dowze Note's own (`ui/widgets.slint`), not Slint's standard widgets:
`Slider` control (neutral track, teal fill and knob, focus ring, arrows,
Page↑/↓, Home/End, accessibility role "slider"), `CheckBox` switch, `LineEdit` field
(neutral frame, teal ring on focus), `SectionTitle` section titles (enough
height for accented capitals: "SOUND SETTING", "HIDDEN TOOLS"), `tooltip` help bubble
of `IconButton`s (also visible on a grayed-out button). Only `ScrollView` and `AboutSlint` remain
Slint's.

## Interface language (nb-i18n)

* **Slint**: `Tr` global (`ui/theme.slint`); a text is written `Tr.t("desktop-…")`. Rust connects
  `Tr.lookup` to `nb_app::i18n::t` for each window (`window::install_tr`: main window,
  presentation, reminder card). `t` reads `Tr.rev`: changing the language increments `rev`, which
  re-evaluates all bindings, then the views produced by Rust are rebuilt (`push_all`).
* **Settings › Appearance › Language**: Français (default) or English; `dowzeNote.locale`
  setting applied at launch, valid for all windows.
* **Texts with values**: `Tr.t1(clé, a)`, `Tr.t2(clé, a, b)`, `Tr.t3(clé, a, b, c)` → Fluent
  message `{ $a }`, `{ $b }`, `{ $c }` (`Tr.lookup-args`, connected to `nb_app::i18n::t_args`); on the
  Rust side, `window::tr`, `tr1`, `tr2`. Integers are passed as numbers (Fluent plurals), the rest as
  text (versions, paths, titles).
* **Keys**: nb-i18n's "shell" catalog (`engine/crates/nb-i18n/locales/shell/fr.ftl` and
  `en.ftl`), prefix `desktop-<fichier>-…`; a text identical to an existing key (core or
  shells) reuses that key. **The entire interface is migrated**: the `ui/*.slint` files and
  the texts produced by `src/*.rs` (toasts, errors, file dialogs, notifications,
  update states). Remaining as literals: brands and proper names (Dowze Note, Google,
  Microsoft, PP-OCRv5…), paper formats (Letter, Legal), LaTeX examples, capture demo
  data (`src/shots.rs`, demo events and engines). The 21 other languages of the "shell" catalog
  receive these keys via nb-i18n's translation tool (for now, English fallback): the nb-i18n
  coverage test flags them.
* **Hidden input field** (keyboard, IME, dictation): the field is no longer cleared on every character;
  Rust keeps a mirror (text, cursor) and replays only the difference computed by
  `nb_app::ime::ime_diff` (`EditCommand::TextImeEdit`). The field starts empty again when the note
  cursor moves another way (click, arrows, another area) or beyond 400 characters at a
  word break. Avoids "BonjourOnjour" with IMEs that return the whole field (Japanese, Chinese, accent menu, dictation).
* Captures `72-anglais-bibliotheque.png` and `73-anglais-editeur-etude.png`: English interface.

## Checks

```sh
cargo clippy -- -D warnings                    # clean (the CI job runs it with --release)
cargo check --target x86_64-pc-windows-msvc    # see ADR-001: skia-bindings needs the MSVC tools
```

The `dowze-note-desktop` job in `.github/workflows/build.yml` builds macOS, Windows and Linux.
