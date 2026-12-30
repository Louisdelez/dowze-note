# Dowze Note for iPad and iPhone — UIKit driven from Rust

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

Dowze Note's iPadOS / iOS application **written 100% in Rust**: not a single line of Swift,
Objective-C or SwiftUI (owner's decision, `docs/adr/ADR-001-interface.md`, last section). Controls are
real UIKit objects created and driven from Rust with `objc2` / `objc2-ui-kit` (so VoiceOver, Dynamic
Type, dark mode, Stage Manager, system menus and popovers come “for free”); the canvas is a Rust
`UIView` backed by a `CAMetalLayer` in which `nb-render` (wgpu / Metal) draws.

> **Status (November 13, 2026)**: all the code **type-checks** (`cargo check` and
> `cargo clippy -D warnings` for `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `x86_64-apple-ios`)
> and the UIKit-free logic is **tested on the host** (35 tests). Nothing has yet been **linked, signed
> or run**: Xcode is not installed on the development machine. See § 6.

## 1. Architecture

```text
apps/dowze-note-ios/                     standalone cargo workspace (CARGO_TARGET_DIR=apps/dowze-note-ios/target)
├── crates/dowze-note-ios-core/          logic WITHOUT UIKit, tested on the host
│   ├── geometry.rs                 points, sizes, rectangles, margins (UIKit pt)
│   ├── layout.rs                   split view columns, note grid/list (Dynamic Type),
│   │                               toolbox (positions, snapping, iPhone at the bottom),
│   │                               popover sizes, page sorter, editor bar
│   ├── gestures.rs                 touch arbiter: Pencil / fingers / palm, “draw with finger”,
│   │                               2-finger pinch-drag, 2-finger tap = undo, 3 fingers = redo
│   ├── pencil.rs                   double-tap and squeeze (Pencil Pro) according to system/Dowze Note preferences,
│   │                               held temporary tool, hover preview
│   ├── input.rs                    nb_ink::touch (RawTouch, EstimationTracker, PalmRejection) re-exported;
│   │                               nb-app PointerEvent (roll, estimation hint), UpdateEstimated
│   ├── text_input.rs               UITextInput model: UTF-16 positions ↔ ranks, marked text (IME)
│   ├── shortcuts.rs                keyboard shortcuts from inventory §25 per context
│   ├── frame.rs                    CADisplayLink cadence (120 Hz while drawing, paused at rest)
│   ├── audio_session.rs            AVAudioSession → AudioCommand::Interruption, recording bar, cadence
│   ├── edit_menu.rs                selection edit menu → EditCommand (color, group, order, lock, image)
│   ├── scenes.rs                   one window per note (iPad), switcher (iPhone), presentation geometry
│   ├── formats.rs                  export formats (PDF, .ntb, Markdown, RTF, text, PNG, JPEG) and import formats
│   ├── sync_ui.rs, study_ui.rs     synchronization settings, review buttons
│   ├── store_kit.rs, managed.rs    original StoreKit → BillingCommand (products, transaction outcome,
│   │                               verification by identifier, restore); managed configuration
│   ├── paywall.rs, links.rs        prompt sheets (Decision); dowze-note:// links
│   ├── reminders.rs                local reminder notification (delay, text, identifiers)
│   ├── transcript_ui.rs            transcription labels, models, live captions
│   ├── graph_form.rs               entry of a graph's bounds and functions
│   ├── settings.rs                 iOS preferences (NSUserDefaults, JSON)
│   └── theme.rs, a11y.rs           Dowze Note colors (light/dark), VoiceOver labels
├── crates/dowze-note-ios/               the application (iOS code under cfg(target_os = "ios"))
│   ├── main.rs                     UIApplicationMain (explanatory stub on the host)
│   ├── app/                        application delegate (menu bar), scene delegate
│   │                               (multi-window, open in a new window, URL, restoration),
│   │                               shared state (nb-app AppCore on SQLite), NSUserDefaults
│   ├── ui/library.rs               UISplitViewController: sidebar (collections, subjects, folders,
│   │                               separators), notes in grid/list (compositional layout),
│   │                               UISearchController, context menus, swipes, drag and drop
│   ├── ui/editor.rs                editor: canvas, navigation bar (renamable title, undo,
│   │                               redo, microphone, pages, share, ⋯), selection menu, shortcuts
│   ├── ui/toolbox.rs               floating, movable and snapping toolbox, position menus
│   ├── ui/popovers.rs              pen/pencil/highlighter/quill popovers, eraser, selection, shapes,
│   │                               text, Pencil palette (UIColorWell, stepped sliders)
│   ├── ui/page_sorter.rs           page manager (reorder, duplicate, bookmark, delete)
│   ├── ui/paper.rs                 paper and format (page or all pages)
│   ├── ui/photos.rs                PHPickerViewController (photos), images dropped at the drop point,
│   │                               insertion via nb_app::images
│   ├── ui/share.rs                 UIActivityViewController, UIDocumentPicker (Files import/export),
│   │                               file drag and drop from/to other apps
│   ├── ui/settings.rs              settings (Pencil, gestures, writing, appearance, default paper)
│   ├── ui/keys.rs                  UIKeyCommand, iPadOS menu bar (UIMenuBuilder)
│   ├── canvas/view.rs              DowzeNoteCanvasView: +layerClass = CAMetalLayer, coalesced/predicted touches,
│   │                               force, altitude, azimuth, roll, estimated properties, UIHoverGestureRecognizer,
│   │                               UIPencilInteraction (tap, squeeze), UIIndirectScribbleInteraction
│   ├── canvas/gpu.rs               wgpu on the CAMetalLayer + nb_app::canvas::CanvasView
│   ├── canvas/display_link.rs      CADisplayLink (preferredFrameRateRange 80–120 Hz)
│   ├── canvas/text_input.rs        UIView conforming to UITextInput (+ Rust UITextPosition/UITextRange)
│   │                               driving nb-text's TextEditor
│   ├── audio.rs                    AVAudioSession (playAndRecord, spokenAudio), interruptions, routes, authorization
│   ├── ui/audio_ui.rs              recording bar, audio panel (nb-audio via Command::Audio)
│   ├── ui/presentation.rs          external display scene (ExternalDisplayNonInteractive role)
│   ├── ui/switcher.rs              note switcher; ui/study.rs study cards; ui/features.rs templates,
│   │                               stickers, search; ui/list_panel.rs rebuildable panel
│   ├── services.rs                 Vision, whisper, calendar, billing, Learn: no clock, requests,
│   │                               StoreKit (observer), UNUserNotificationCenter, ASWebAuthenticationSession
│   ├── net.rs                      NSURLSession (Dowze Note server + token, responses on the main thread)
│   ├── ui/transcript_ui.rs, ui/learn_ui.rs, ui/calendar_ui.rs, ui/billing_ui.rs, ui/graph_ui.rs
│   │                               transcriptions, Learn and chat, calendar, billing, graph and writing
│   └── files.rs                    folders, import (PDF, .ntb), export (PDF, .ntb), security-scoped URLs
├── resources/                      Info.plist (template), entitlements, Assets.xcassets (icon, colors), PNG icons
└── scripts/                        check-ios.sh (without Xcode), build-ios.sh (with Xcode)
```

### Principles

* **A single language.** The necessary Objective-C classes (delegates, controllers, views, action
  targets, text positions) are defined in Rust with `objc2::define_class!` and registered in the
  runtime at launch; `UIApplicationMain` receives the name of the Rust delegate class.
* **No storyboard.** Launch screen via `UILaunchScreen` (catalog color), scenes via
  `UIApplicationSceneManifest` → `DowzeNoteSceneDelegate`.
* **Shared core.** All screen state comes from `nb-app` (`AppCore`, `LibraryController`,
  `EditorController`, `CanvasView`); the shell only presents and relays. Any modification goes
  through `AppCore::dispatch(Command)` when a command exists (library: favorite, duplicate, recover,
  purge, empty trash, committed search, subjects / folders / separators, rename, delete, move,
  expand, sort, presentation; editor: `PointerEvent`, `UpdateEstimated`, `SetInsets`, tools, color,
  thickness, undo, zoom, pages). Direct calls to `EditorController` remain where there is no command:
  cut / copy / paste / duplicate / delete selection, page manager operations, paper, layout, toolbox
  styles (popovers), toolbox position, image insertion (`nb_app::images`), thumbnails
  (`CanvasView::begin_thumbnail`). `nb-app` callbacks are queued then dispatched *after* the state
  borrow (no double borrow when UIKit calls back a data source during a `reloadData`).
* **Canvas master of its touches.** UIKit gesture recognizers would cancel touches and delay the
  stroke: the canvas receives all `UITouch`es and the `dowze-note-ios-core` arbiter decides (Pencil →
  stroke; fingers → navigation, undo, redo; palm → ignored). Only hover and toolbox movement use
  recognizers.
* **Latency.** `coalescedTouches` + `predictedTouches` to `StrokeBuilder` (via
  `Command::PointerEvent`); final forces / angles (`touchesEstimatedPropertiesUpdated:`) via
  `Command::UpdateEstimated`; `CAMetalLayer.presentsWithTransaction = NO`, 3 drawables,
  `CADisplayLink` at 120 Hz while drawing, paused at rest.
* **Accessibility.** Labels, hints and traits on every button, cell, slider and switch; canvas
  `allowsDirectInteraction` (VoiceOver lets the Pencil through) with a value “Page n of m, zoom z%”;
  `preferredFontForTextStyle` fonts + Dynamic Type (grids recomputed), large content viewer on the
  bar buttons.
* **iPhone.** Compact size class: collapsed split view, “Folders” menu, toolbox at the bottom,
  popovers as sheets (medium and large detents), reduced editor bar.

## 2. What is done, by requirement

| Requirement | Where | Status |
|---|---|---|
| `UIApplicationMain`, Rust application and scene delegate, multi-window / Stage Manager | `app/` | compiles |
| Info.plist: microphone, speech recognition, photos (read, add), camera; .ntb/.note/.pdf types; exported UTI `ch.dowzenote.ntb`, imported `ch.dowzenote.legacy-note`; open in place; Files; background audio; 120 Hz iPhone | `resources/Info.plist` | `plutil -lint` OK |
| Launch screen, icon (from `apps/dowze-note/assets/icon.svg`, full bleed) | `resources/` | PNGs generated |
| Library: split view, sidebar, compositional grid/list, search, context menus, swipes, drag and drop (folders, new window, other apps) | `ui/library.rs`, `ui/share.rs` | compiles |
| Editor: bar (rename, undo/redo, microphone, pages, share, ⋯), floating toolbox, popovers, page sorter, paper, share, document picker, Files | `ui/` | compiles |
| Settings, VoiceOver, Dynamic Type, dark mode, `UIKeyCommand`, compact iPhone | `ui/` + `dowze-note-ios-core` | compiles / tests |
| Metal + wgpu canvas, coalesced/predicted touches, force, altitude, azimuth, estimated properties, Pencil/finger filtering, palm rejection, “draw with finger” | `canvas/` + `gestures.rs`, `input.rs` | compiles / tests |
| Hover (`zOffset`), `UIPencilInteraction` (tap, squeeze), roll (iOS 17.5+, checked via `respondsToSelector:`) | `canvas/view.rs`, `pencil.rs` | compiles / tests |
| Pinch, 2-finger drag, 2-finger tap = undo, 3 fingers = redo | `gestures.rs` | tests |
| `CADisplayLink` 120 Hz (`preferredFrameRateRange`) | `canvas/display_link.rs`, `frame.rs` | compiles / tests |
| Scribble (`UIIndirectScribbleInteraction`) and `UITextInput` → nb-text `TextEditor` (IME, marked text) | `canvas/text_input.rs`, `text_input.rs` | compiles / tests |
| Audio: single `nb-audio` service (`AudioController::native`, cpal / Core Audio) via `Command::Audio`, `playAndRecord` + `spokenAudio` session, interruptions and routes → `AudioCommand::Interruption`, recording bar, audio panel, playback on the canvas | `audio.rs`, `ui/audio_ui.rs`, `audio_session.rs` | compiles / tests |

| Thumbnails: note (saved every N ops and on close, shown in the grid) and pages (manager), **non-blocking** off-screen rendering (`begin_thumbnail` + `Readback::try_take`, one per frame) | `canvas/view.rs`, `ui/library.rs`, `ui/page_sorter.rs` | compiles |
| Images: `PHPickerViewController`, image files, drag and drop at the drop point (`nb_app::images`) | `ui/photos.rs`, `ui/share.rs` | compiles |
| `UITextInput` / Scribble: caret, selection rectangles (Rust `UITextSelectionRect`), frame, touch via `AppCore::editing_text_geometry` | `canvas/text_input.rs` | compiles |

Known limitations: vertical caret movement with the keyboard, audio playback and transcription
(phase 2/4), effects of a `PointerEvent` (text block created, selection menu) read back from state
for lack of being returned by the command.

### Phase 2 (`nb-app` commands)

| Function | Where | Status |
|---|---|---|
| `Command::Edit` / `EditCommand` wherever a command exists (pointer → `Effect`, selection, images, pages, paper, layout, tools, toolbox, text, search, cards, formats) | `canvas/`, `ui/` | compiles |
| Selection edit menu (`UIEditMenuInteraction`): cut, copy, paste, duplicate, delete, color, group / ungroup, order (4), lock, unlock page; image only: crop (apply, cancel, whole image), rotate, flip; save as sticker | `ui/editor.rs`, `edit_menu.rs` | compiles / tests |
| Page manager: go to, move, duplicate, bookmark, rotate, delete, add; paper and format (page or all); layout | `ui/page_sorter.rs`, `ui/paper.rs` | compiles |
| Multiple notes: one window per note on iPad (reactivated if already open, system Split View / Stage Manager), note switcher (⌘⇧S, ⋯ menu; the only way on iPhone) | `scenes.rs`, `ui/switcher.rs`, `app/scene.rs` | compiles / tests |
| Presentation on an external display: `UIWindowSceneSessionRoleExternalDisplayNonInteractive` scene, canvas copied at the screen's scale | `ui/presentation.rs`, `canvas/view.rs` | compiles / tests |
| Focus mode (bar, toolbox and library hidden, exit button, Escape) | `ui/editor.rs` | compiles |
| Templates (previews, new page or background), stickers (save, insert, rename, delete), image → ink (photo or file), photos into pages | `ui/features.rs`, `ui/photos.rs` | compiles |
| Search: excerpts in the note list; ⌘F, ⌘G, ⇧⌘G in the note | `ui/library.rs`, `ui/features.rs` | compiles |
| Study cards: decks, cards, TXT / CSV / `.apkg` import, CSV export, review (4 ratings with due dates) | `ui/study.rs`, `study_ui.rs` | compiles / tests |
| Exports via the share sheet: PDF, `.ntb`, Markdown, RTF, text, pages PNG / JPEG, library archive; imports (picker, drag and drop, “Open in”): `.ntb`, PDF, images, `.apkg` / CSV / TXT, archive | `ui/share.rs`, `files.rs`, `formats.rs` | compiles / tests |
| Synchronization: status, server and token, “Sync now”; disabled by default (empty address), native WebSocket transport, `Command::Tick` clock | `ui/settings.rs`, `app/state.rs`, `sync_ui.rs` | compiles / tests |
| Pencil: double-tap and squeeze → eraser / previous tool depending on preferences; hover cursor (tip disc) | `canvas/view.rs`, `pencil.rs` | compiles / tests |
| Formulas (`math` feature of `nb-app`) | `Cargo.toml` | compiles |

### Phase 3 (transcription, recognition, Learn, calendar, billing)

| Function | Where | Status |
|---|---|---|
| Local transcription (whisper.cpp via `nb-transcribe`, CPU): “Transcriptions” panel from the audio panel — sections per recording, status and progress, start / cancel, segments (touch → `SeekTo` → `AudioCommand::Seek`), speakers, language, models (download with progress, stop, use, delete), copy all; live captions (`SetLiveCaptions`, `LiveTranscription` gate) and caption banner in the editor | `ui/transcript_ui.rs`, `ui/editor.rs`, `services.rs`, `transcript_ui.rs` | compiles / tests |
| Apple Vision recognition (`VisionRecognizer` line + `default_ocr` OCR) installed at launch; selection menu “Convert” → text / formula (LaTeX) / graph (`ConvertSelection`); handwriting indexing at idle (one page per clock tick) into search; settings (language, formulas, indexing) | `services.rs`, `ui/graph_ui.rs`, `edit_menu.rs` | compiles / tests |
| Graphs (`nb-plot`): Insert › Graph…, “Edit graph…” on a single selected graph (`GraphCommand::Insert` / `Update`) — 1 or 2 functions, x / y bounds (π accepted), grid, notable points, π ticks, curves only | `ui/graph_ui.rs`, `graph_form.rs` | compiles / tests |
| Learn and Chat (`Command::Learn`): note tasks (summary, key points, actions, quiz, flashcards, cloze tests, complete my notes) with status, cancel and insertion; quiz session; note chat (⋯ menu) or whole-library chat (library + button) with tools consent, stop, retry, previous threads; shell actions (`open_note`, `start_recording`, `open_learn` → `ChatToolResult`, converted PDF imported, links); quota | `ui/learn_ui.rs`, `services.rs` | compiles |
| Calendar (`CalendarController`, driven by the shell): HTTP requests via `NSURLSession` (server base + token, or absolute ICS), Google / Microsoft sign-in via `ASWebAuthenticationSession` (return `dowze-note://calendar-connected` → `OAuthReturned`), ICS link, sync, “Upcoming” day by day (open / start a note / record), reminder card in the panel **and** `UNUserNotificationCenter` local notification (category with “Record” and “Join”, scheduled on `next_wake_ms`), syllabus import (document picker → `SyllabusStart` → re-read → “Add course”) | `ui/calendar_ui.rs`, `services.rs`, `net.rs`, `reminders.rs`, `links.rs` | compiles / tests |
| Billing (`BillingController`) with **original StoreKit** (`SKProductsRequest`, `SKPaymentQueue`, Rust observer): localized prices, `SKMutablePayment` purchase with `applicationUsername` = `appAccountToken` (UUID), verification by **transaction identifier** (`POST /v1/billing/apple/transactions`) then entitlements pushed (`EntitlementsPushed`), transaction finished only after server approval; cancelled / pending / failed → `StoreResult`; restore (`restoreCompletedTransactions`, each identifier verified); manage subscription; offer code; gate prompts (note creation, live transcription, chat, Learn); managed configuration `com.apple.configuration.managed` (`ManagedConfigSource`, re-read on every change) | `ui/billing_ui.rs`, `services.rs`, `store_kit.rs`, `managed.rs`, `paywall.rs` | compiles / tests |
| `dowze-note://` links (scene): calendar, Stripe (`StripeReturned`), `dowze-note://note/<id>` | `app/scene.rs`, `links.rs` | compiles / tests |
| Info.plist: `CFBundleURLTypes` (`dowze-note`), `NSAppTransportSecurity` / `NSAllowsLocalNetworking` (server on the local network), `NSLocalNetworkUsageDescription`, permission texts (microphone, speech recognition, photos, camera, notifications) | `resources/` | `plutil` |

**Why original StoreKit.** StoreKit 2 (`Product.purchase`, `jwsRepresentation`, `appAccountToken`) exists
only in Swift; a Swift bridge is excluded (100% Rust rule). The original Objective-C API does not
provide a signed transaction (JWS) but the transaction identifier, which the server resolves through
the App Store Server API. An `applicationUsername` containing a UUID is copied by Apple into
`appAccountToken`.

**On the server side (`server/src/rights`), observed by reading:** `POST /v1/billing/apple/transactions
{transaction_id}` exists and resolves the identifier through `GET /inApps/v1/transactions/{id}`.
Missing:
1. a **Sandbox** fallback when production answers 404 (TestFlight and test accounts) — only the
   production URL is queried;
2. `/v1/billing/restore` only accepts a list of JWS: also accept `{"apple_transaction_ids":
   [...]}` (the shell currently verifies each identifier one by one);
3. resolution requires `DOWZE_NOTE_APPLE_IAP_KEY_ID`, `DOWZE_NOTE_APPLE_IAP_ISSUER_ID` and
   `DOWZE_NOTE_APPLE_IAP_PRIVATE_KEY` (App Store Connect In-App Purchase key): to be documented for
   the host.

These requests were taken up by `nb-app` and adopted in phase 4 (below).

### Phase 4 (App Store review blockers, new `nb-app` APIs)

| Function | Where | Status |
|---|---|---|
| **Sign in with Apple** (`ASAuthorizationAppleIDProvider` / `ASAuthorizationController`, Rust delegate and anchor): random nonce (`SecRandomCopyBytes`), SHA-256 in the Apple request, raw value to the server with the identity token and authorization code; official `ASAuthorizationAppleIDButton` button (class obtained from the runtime); `com.apple.developer.applesignin` entitlement | `account.rs`, `ui/account_ui.rs`, `auth.rs`, `resources/*entitlements` | compiles / tests |
| **Sign-in screen**: server address, “Continue with Apple”, email link (`POST /v1/auth/magic-link`, return `dowze-note://auth/magic?token=` → `/verify`); tokens in the **keychain** (`kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`), access token passed to `SyncConfigure`, refresh before expiry and on 401 (request replayed once), sign-out | `account.rs`, `ui/account_ui.rs`, `net.rs`, `links.rs` | compiles / tests |
| **Account deletion in the app**: Settings › Account › Delete account, confirmation, `DELETE /v1/me`, displayed erasure date (30-day grace period), all sessions closed; cancel = sign in again before the date (the server cancels on sign-in), “Cancel deletion (sign in again)…” button; link to cancel the App Store subscription | `ui/account_ui.rs`, `account.rs` | compiles / tests |
| **AI consent** before the first use of Learn, chat and syllabus analysis: content is sent to Anthropic for processing; recorded consent (text version, date), withdrawal in Settings › Account; minors: AI disabled by default (`GET /v1/me/privacy` profile), activation offered (`PATCH /v1/me {ai_enabled}`), refused for under-13s and schools | `consent.rs`, `account.rs`, `ui/account_ui.rs`, `ui/learn_ui.rs`, `ui/calendar_ui.rs` | compiles / tests |
| **Report an AI response** (chat turns by `turn_index`, Learn results; `LearnCommand::ReportAnswer`, `ReportState` state shown under the button): reason (the 8 from the API: inaccurate, dangerous, offensive, sexual, self-harm, privacy, copyright, other), comment (≤ 1,000 characters); offline, 429 or server error → queue on the device around the core, retried every minute; definitive refusal → abandoned | `report.rs`, `account.rs`, `ui/account_ui.rs` | compiles / tests |
| **`PrivacyInfo.xcprivacy`**: no tracking, data types from `docs/conformite/app-store-confidentialite.md`, API reasons (`C617.1`, `35F9.1`, `CA92.1` + `AC6B.1`, `E174.1` — free space checked before downloading a transcription model); copied into the bundle by `build-ios.sh` and `project.yml`; checked by a host test against the label | `resources/`, `privacy_manifest.rs` | `plutil` / tests |
| **Single `nb-app` network queue**: `Command::Calendar` / `Command::Billing` (core controllers, no more copy in the shell), `TakeNetRequests` → generic `NSURLSession` executor (queue headers, `Range`, multipart, timeouts, ICS limited to 5 MB and to https) → `NetResponse`; also serves library re-reads, log catch-up and synchronization assets | `net.rs`, `net_plan.rs`, `services.rs` | compiles / tests |
| **StoreKit 1**: purchase → `StoreResult::AppStoreTransaction { transaction_id }` (the core verifies, “Verifying…”); restore → `BillingCommand::RestoreAppleTransactions`; shell-side verification removed; transactions finished when the core has decided (success or definitive refusal) | `services.rs` | compiles |
| “Shared with me” (`Collection::Shared`) in the sidebar and the iPhone “Folders” menu, before the trash, when the core provides the row; collection rows of the core view separated from folders (“Move to” menu) | `ui/library.rs` | compiles |
| `owned_note_count()` (gates and gauge), `Command::Duplicate` → `Reply::Ok` for a synchronized note (“the copy arrives through synchronization”); placeholders for missing assets: banner “N items downloading…” from `EditorRecord::missing_assets` | `ui/library.rs`, `ui/billing_ui.rs`, `ui/editor.rs` | compiles |
| **Localization**: language chosen from `NSLocale.preferredLanguages` (`l10n::preferred_locale` → `set_locale`, core and shell), `CFBundleLocalizations` (23 languages); shell texts as **keys** (676 messages, CLDR plurals) in `nb-i18n/locales/shell/` (23 languages); `nb-app` migration table applied (`label_text`, `name_text`, `category_text`) | `l10n.rs`, `locales/`, the whole shell | tests |

**Catalogs.** The 676 shell keys live in `nb-i18n` (`locales/shell/`, 23 languages, same bundle as the
core); `l10n::SOURCES` is empty and all lookups go through `nb_app::i18n`. A host test checks that every
key cited by the code (`t(…)`, `t_args(…)`, `tk(…)`) exists in all 23 languages. Remaining in French:
default file names, a few log and internal error messages.

**Server (endpoints in place):**
* `POST /v1/auth/apple/native {identity_token, authorization_code, nonce (brut), given_name?,
  family_name?, client_id?, device_id?}` → `{user, tokens, apple: {private_email}}`: first and last name
  sent on the **first** authorization (Apple never gives them again), `client_id` = bundle identifier.
* `POST /v1/ai/reports` `{target: "chat", thread_id, turn_index, reason, comment?}` or `{target:
  "job", job_id, reason, comment?}`: 201 and 200 `already_reported` = sent, 429 = queued, 400 / 404 =
  abandoned; comment limited to 1,000 characters.
* Sandbox fallback for transaction resolution (TestFlight): done. The host still has to provide the
  In-App Purchase key.

**Reports:** the core sends (`LearnCommand::ReportAnswer`, `LearnRecord::report`) with the server's
`turn_index` (`ChatMessageRecord::turn_index`; “Report” inactive while it is `None`); since the core
keeps nothing offline, the shell keeps its persisted queue around it (transient failure → retry every
minute, definitive refusal → abandon).

## 3. Verifying without Xcode (today)

```bash
cd apps/dowze-note-ios
./scripts/check-ios.sh          # host tests + check + clippy -D warnings for 3 iOS targets + plist
./scripts/check-ios.sh quick    # device only
```

Without the iOS SDK, the C build scripts of two dependencies (sqlite from `nb-store`, `psm` from typst)
find no headers: the script lends them the macOS SDK via `SDKROOT` — enough for checking (nothing is
linked). whisper.cpp (transcription, built by cmake) is then compiled without BLAS (`GGML_BLAS=OFF`,
`GGML_NATIVE=OFF`): CMake does not find Accelerate in the macOS SDK for `CMAKE_SYSTEM_NAME=iOS`. With
Xcode, the real iOS SDK is used automatically (Accelerate included). Without cmake,
`cargo check --no-default-features` removes transcription.

## 4. Building and running once Xcode is installed

### 4.1 Prepare the machine (once)

1. Install **Xcode** (App Store), open it once (accept the license, additional components), then add
   the iOS platform (Xcode › Settings › Components › iOS) for the simulators.
2. ```bash
   sudo xcode-select -s /Applications/Xcode.app/Contents/Developer
   sudo xcodebuild -license accept
   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
   ```
3. Check: `xcrun --sdk iphoneos --show-sdk-path` prints a path.

### 4.2 Simulator

```bash
cd apps/dowze-note-ios
./scripts/build-ios.sh sim                          # build, DowzeNote.app, ad hoc signing, install, launch
DOWZE_NOTE_SIM="iPad Pro 13-inch (M4)" ./scripts/build-ios.sh sim
```

The script chooses the target according to the Mac: `x86_64-apple-ios` on Intel,
`aarch64-apple-ios-sim` on Apple silicon. The app logs appear in the terminal (`simctl launch
--console-pty`). The simulator has no Pencil: the stroke is tried with the pointer (type
`indirectPointer`, treated as a stylus without pressure) or with “draw with finger” (Settings).

### 4.3 Apple Developer account, team, provisioning

1. **Account**: an Apple ID is enough to sign on your own devices (“Personal Team” team, profiles
   valid for 7 days); TestFlight and the App Store require the **Apple Developer Program** ($99/year).
   Add the account in Xcode › Settings › Accounts.
2. **Team identifier** (`DOWZE_NOTE_TEAM_ID`): developer.apple.com › Account › Membership details
   (10 characters, e.g. `ABCDE12345`), or `security find-identity -v -p codesigning` (in parentheses).
3. **Certificate**: Xcode › Settings › Accounts › Manage Certificates › “+” › *Apple Development*
   (and *Apple Distribution* for TestFlight).
4. **App identifier**: developer.apple.com › Certificates, IDs & Profiles › Identifiers › “+” ›
   App IDs › `ch.dowzenote.DowzeNote` (or your `DOWZE_NOTE_BUNDLE_ID`). Capabilities: none required
   today (iCloud, Sign in with Apple will come in phase 3).
5. **Device**: connect the iPad, *Trust this computer*, then enable Settings › Privacy & Security ›
   **Developer Mode** (restart). Register it in Devices (Xcode does this when opening Window › Devices
   and Simulators).
6. **Provisioning profile**: Profiles › “+” › *iOS App Development* › App ID › certificate › devices ›
   download the `.mobileprovision` (double-click to install) — or let the script find it in
   `~/Library/Developer/Xcode/UserData/Provisioning Profiles` and
   `~/Library/MobileDevice/Provisioning Profiles`. For distribution: *App Store Connect* profile.

### 4.4 Device

```bash
export DOWZE_NOTE_TEAM_ID=ABCDE12345
./scripts/build-ios.sh device                       # arm64 build, profile, signing, install (devicectl), launch
DOWZE_NOTE_PROFILE=~/Downloads/DowzeNote_Dev.mobileprovision DOWZE_NOTE_DEVICE=<UDID> ./scripts/build-ios.sh device --release
```

Installation via `xcrun devicectl` (Xcode 15+), otherwise `ios-deploy` (`brew install ios-deploy`).
On first launch of a “Personal Team” signature: Settings › General › VPN & Device Management › trust
the developer.

### 4.5 TestFlight / App Store

1. App Store Connect › Apps › “+”: name *Dowze Note*, identifier `ch.dowzenote.DowzeNote`, SKU.
2. API key: App Store Connect › Users and Access › Integrations › App Store Connect API › “+”
   (*App Manager* role); place `AuthKey_<KEYID>.p8` in `~/.appstoreconnect/private_keys/`.
3. ```bash
   export DOWZE_NOTE_TEAM_ID=ABCDE12345 ASC_KEY_ID=<KEYID> ASC_ISSUER_ID=<ISSUER-UUID>
   DOWZE_NOTE_BUILD=42 ./scripts/build-ios.sh ipa          # release, “Apple Distribution”, DowzeNote.ipa, upload
   ```
   Without the API key, upload `build/ipa/DowzeNote.ipa` with the **Transporter** app.
4. In App Store Connect › TestFlight: fill in encryption compliance (the Info.plist declares
   `ITSAppUsesNonExemptEncryption = NO`), add internal/external testers. Increment
   `DOWZE_NOTE_BUILD` on each upload.

### 4.6 Xcode project (optional, XcodeGen)

The `build-ios.sh` script is enough. To debug in Xcode (Instruments, LLDB breakpoints):

```bash
brew install xcodegen
DOWZE_NOTE_TEAM_ID=ABCDE12345 ./scripts/gen-xcode.sh   # resources/xcode/Info.plist + DowzeNote.xcodeproj
open DowzeNote.xcodeproj                               # ▶︎ on a simulator or an iPad
xcodebuild -project DowzeNote.xcodeproj -scheme Dowze Note -destination 'platform=iOS Simulator,name=iPad Pro 13-inch (M4)' build
```

`project.yml` describes an app with no Swift / Objective-C source: a script phase
(`scripts/xcode-cargo.sh`) runs `cargo build` for Xcode's platform and architecture and places the
executable in the bundle before signing; Xcode compiles the asset catalog and signs. Xcode's Info.plist
is derived from the template (microphone, speech recognition, photos, camera, background audio,
document types, external display scene). **Not verified**: in particular, that Xcode accepts an
application target with no compiled source (otherwise, fallback: `build-ios.sh`).

### 4.7 Icons

`resources/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png` (catalog compiled by `actool`) and
`resources/icons/AppIcon-*.png` (fallback) are generated from `resources/AppIcon.svg` — our original
icon (`apps/dowze-note/assets/icon.svg`) full bleed, iOS rounds the corners itself. To regenerate:
`./scripts/build-ios.sh icons` (Quick Look + `sips`, without transparency).

### 4.8 PDF

By default, `nb-pdf` tries pdfium (dynamic library, impossible outside a framework on iOS) then falls
back to **hayro** (pure Rust). For statically linked pdfium: provide an iOS `libpdfium.a` and
`PDFIUM_STATIC_LIB_PATH=… DOWZE_NOTE_FEATURES=pdfium-static ./scripts/build-ios.sh device`.

## 5. Evaluated tools (not adopted)

| Tool | What it brings | Why not (or not yet) |
|---|---|---|
| `cargo-bundle` | `.app` from `Cargo.toml` | poorly configurable Info.plist (scenes, UTI, document types), no `actool`, no signing or installation |
| `cargo-mobile2` (Tauri) | generates an Xcode project (XcodeGen) and launches | adds an Xcode project to maintain and a template designed for WebView/winit; our script does the equivalent in 220 readable lines |
| `xbuild` (rust-mobile) | build + signing without Xcode (via `apple-codesign`) | experimental, poorly maintained; still requires the iOS SDK to link |
| `apple-codesign` (`rcodesign`) | signing and notarization in pure Rust, useful in Linux CI | interesting for CI: would replace `codesign`; to evaluate when an iOS CI exists |
| `ios-deploy` | on-device installation/debugging | fallback if `devicectl` (Xcode 15+) is absent |

Evaluation based on documentation and experience, **not executed here** (no Xcode).

## 6. What is verified / what is not

Verified here (Intel Mac, macOS 26, Rust 1.98, Command Line Tools only):

* `cargo test -p dowze-note-ios-core`: **55 tests** (layouts, gesture arbiter, Pencil and hover, touch
  conversion and estimated corrections → `UpdateEstimated`, UITextInput model with Japanese IME,
  conflict-free shortcuts, display cadence, audio interruptions and routes → `nb-audio` commands,
  recording bar, selection edit menu, one window per note, presentation geometry, import / export
  formats, synchronization address and state, review, preferences, theme; StoreKit products and
  transaction outcomes, managed configuration, gate sheets, `dowze-note://` links, notification
  reminders, transcription labels, graph entry, “Convert” menu; sign-in, tokens and account deletion,
  AI consent, reports, network queue request plan, catalogs and language, privacy manifest);
* `cargo check` and `cargo clippy --all-targets -- -D warnings` for `aarch64-apple-ios`,
  `aarch64-apple-ios-sim` and `x86_64-apple-ios` (macOS SDK lent to the C scripts), **whisper.cpp
  included** (`whisper-rs` compiles for iOS, CPU, without BLAS in this mode);
* valid Info.plist and entitlements (`plutil -lint`), valid JSON catalog.

**Not verified** (requires Xcode and a device): linking (frameworks, sqlite and pdfium compiled for
iOS), signing, launching; real UIKit behavior (registration of Rust classes, scene lifecycle, layout,
popovers, menus, drag and drop, VoiceOver, Dynamic Type); wgpu surface on the `CAMetalLayer`;
thumbnails and GPU playback; photo picker (class obtained from the runtime); latency and 120 Hz;
Pencil (pressure, tilt, hover, tap, squeeze, roll); Scribble and IME; audio capture and playback (cpal
on Core Audio, session, interruptions, background); external display (scene, mirroring); multiple
windows and session reactivation; synchronization WebSocket transport (no server here); templates,
stickers and image → ink on screen; Xcode project (XcodeGen not installed here); possible conflicts
between controller `UIKeyCommand`s and those of the menu bar. Phase 3: linking whisper.cpp and Vision,
transcription speed on the device, model downloads; real Vision recognition (conversion, indexing);
any server request (Learn, chat, calendar, billing — no server here); `ASWebAuthenticationSession` and
the `dowze-note://` return; local notifications and their actions; StoreKit (products, purchase,
restore, sandbox) — requires App Store Connect; MDM-managed configuration. Not done: `FlashcardImport`
gate (the number of cards is only known after `nb-app` parses the file). Phase 4: real Sign in with
Apple (app identifier, entitlement, server endpoint), keychain, end-to-end magic link, account
deletion and token refresh against a real server, reports against the real server, network queue and
synchronization assets against a server, rendering of translated texts (lengths, mirrored Arabic and
Hebrew), App Store Connect acceptance of the privacy manifest; “Shared with me” screen with real
shared notes.

## 7. Expected dependencies on other crates

* **nb-app** (consumed, not modified) — used: `Command::Edit` / `EditCommand` (including the pointer's
  `Effect`), library, search, archive and synchronization commands, `Tick`, `Command::Audio` and
  `AudioController::native`, `editing_text_geometry` and the text session (`text_session`, `Text*`
  commands), thumbnails, `images`, `vectorize`, `templates`, `stickers`, `tabs::switcher_entries`,
  `image_export`, `ui_state` (focus mode, presentation), `math` feature. Direct calls remain (no
  command): note title (`set_title`), templates, stickers, image → ink, page image export, thumbnails;
  read-only access to state (tools, pages, text session, audio views). Wishes: commands for these
  operations; an `EffectRecord` also for `Command::TapTool` (tray open); nb-app README up to date.
* **nb-ink** — used: `nb_ink::touch` (`RawTouch`, `TouchKind`, `EstimationTracker`, `PalmRejection`),
  `InputSample.major_radius`. The gesture arbiter keeps its own palm threshold (it adds the delay
  after the Pencil and multi-finger gestures).
