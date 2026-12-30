# Dowze Note for Android

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

Dowze Note's Android shell, **100% Rust**: no line of Java or Kotlin written by us, no
Gradle. Interface decision: `docs/adr/ADR-001-interface.md`, section "Android Addendum".

| Layer | Choice |
|---|---|
| Interface | Slint 1.18.1 (Skia on wgpu 30) on `android-activity` 0.6 (`NativeActivity`), **same screens as the desktop** (`apps/dowze-note-desktop/ui/*.slint`) in a mobile window (`ui/mobile.slint`: compact library on phone, action sheets, settings, "About" with `AboutSlint`) |
| Logic | `nb-app` (library, editor, toolbox, pages, PDF, tantivy search, audio, **whisper.cpp transcription**, **PP-OCRv5 recognition**, graphs, synchronization, calendar, subscriptions, Learn, i18n) |
| Page | `nb-render` via `nb_app::canvas::CanvasView` in a wgpu texture shared with Slint (Vulkan; GLES via wgpu if no Vulkan driver) |
| Stylus | Raw `MotionEvent`s (pressure, tilt, orientation, tool type, historical samples, hover, button/eraser) through a hook added to Slint's Android backend (`vendor/`); palm rejection by `nb_ink::touch::PalmRejection`; pinch to zoom |
| TalkBack | Slint element tree (`ElementHandle`) → AccessKit → `accesskit_android` (precompiled Java class from the AccessKit project, loaded in memory); touch exploration relayed |
| Android (JNI, `jni` crate) | document picker and creation (Storage Access Framework), read/write by descriptors, share sheet, runtime permissions, foreground recording service, system language, `dowze-note://` links and files opened with Dowze Note |
| Java classes required by Android | **generated as DEX bytecode by Rust** (`crates/dexgen`, table in `crates/dowze-note-android-core/src/jclasses.rs`); all method bodies are Rust `native` methods registered in `JNI_OnLoad` |
| Build | `cargo xtask` (Rust): libraries per ABI, `classes.dex`, generated manifest, icon drawn in Rust, `aapt2`, `zipalign`, `apksigner`; AAB in protobuf format |

## Tree

```
apps/dowze-note-android/
  Cargo.toml                 standalone workspace (+ [patch] of the Slint backend)
  ui/mobile.slint            mobile window; imports ../../dowze-note-desktop/ui/*.slint
  crates/dexgen/             DEX 035 writer (header, sorted pools, code, map, Adler-32, SHA-1)
  crates/dowze-note-android-core/ logic tested on the host: Java classes (data), manifest,
                             MotionEvent → RawTouch, AccessKit tree, language, MIME
  crates/dowze-note-android/      the `libdowze_note_android.so` library
    src/lib.rs               android_main, platform shims
    src/app.rs               state, Slint views, canvas rendering, input, latency
    src/wire.rs              callbacks of the Slint globals (Lib, Ui, Ed, Au, Droid)
    src/input.rs             MotionEvent hook, palm rejection, pinch, hover
    src/a11y.rs              TalkBack bridge
    src/audio.rs             nb-audio (AAudio via cpal), permission, foreground service
    src/files.rs             import / export / share
    src/droid/               JNI: globals, native methods, SAF, service
    src/graph.rs             graph editor (Convert / Insert / Edit / Rotate)
  crates/live-check/         host test: PCM tap → live transcription (nb-app)
  vendor/                    patched Slint 1.18.1 Android backend (see vendor/README.md)
  xtask/                     build (APK, AAB, install, captures)
  captures/                  emulator captures
```

## Build and run

Prerequisites: Rust ≥ 1.92 with `aarch64-linux-android` and `x86_64-linux-android`; Android SDK
(`ANDROID_HOME`, default `~/Library/Android/sdk`) with `platforms;android-35`, `build-tools;35.0.0`,
`ndk;27.2.12479018`; JDK 17 (`JAVA_HOME`, default `/usr/local/opt/openjdk@17`) — required by
Slint's Android backend, which compiles its own Java file, and by `apksigner`; pdfium:
`engine/crates/nb-pdf/scripts/fetch-pdfium.sh android-arm64` and `android-x64`.

```sh
cd apps/dowze-note-android
cargo test -p dexgen -p dowze-note-android-core -p xtask   # host tests
cargo xtask apk --abi x86_64                          # debug APK for the emulator
cargo xtask apk --release                             # arm64-v8a + x86_64 (key: see below)
cargo xtask aab --release                             # Android App Bundle
cargo xtask install && cargo xtask run                # emulator or device (adb)
cargo xtask shot 01-bibliotheque                      # capture → captures/
```

Production signing: `DOWZE_NOTE_ANDROID_KEYSTORE`, `DOWZE_NOTE_ANDROID_KEY_ALIAS`, and the password
in `DOWZE_NOTE_ANDROID_KEYSTORE_PASS` (read by `apksigner` from the environment). Without them, the
SDK debug key is used (a warning is displayed).

Emulator (Intel Mac, Hypervisor.framework):

```sh
sdkmanager "emulator" "system-images;android-35;google_apis;x86_64"
# AVD "encre35" (1600×2560 tablet, 320 ppi): ~/.android/avd/encre35.avd/config.ini
emulator -avd encre35 -no-window -gpu host -no-snapshot
```

## Permissions (generated manifest)

`INTERNET`, `ACCESS_NETWORK_STATE`, `RECORD_AUDIO` (requested on first recording),
`FOREGROUND_SERVICE` + `FOREGROUND_SERVICE_MICROPHONE` (service `RecordingService`, type
`microphone`), `POST_NOTIFICATIONS` (Android 13+, requested with the microphone), `WAKE_LOCK`.
Intent filters: launcher, `dowze-note://`, PDF (`content:`/`file:`), `.ntb`
(`application/octet-stream`, path pattern `.ntb`), share to Dowze Note (PDF, images).
Provider `dev.dowzenote.android.files` (not exported, `grantUriPermissions`) for the share sheet.

## Verified on the emulator (November 14, 2026)

Android 15 emulator (API 35, `google_apis`, x86_64, 1600×2560 tablet at 320 ppi) on an Intel Mac
(Hypervisor.framework), GPU `-gpu host` (gfxstream → Metal). Captures in `captures/`.

| Feature | Result | Evidence |
|---|---|---|
| Classes generated by `dexgen` | ✔ ART loads `DowzeNoteActivity`; its static initializer loads `libdowze_note_android.so` (`nativeloader … caller=base.apk : ok`), `JNI_OnLoad` registers the native methods | logcat |
| Startup | ✔ `am start -W`: 2.2 s to the activity; first frame ≈ 1.9 s after `android_main` (release APK) | logcat |
| Rendering | ✔ Slint (Skia on wgpu/Vulkan) + `nb-render` page in a shared texture, 4× MSAA | `02-editeur*.png` |
| Library | ✔ creation, opening, SQLite persistence across launches, thumbnails, collections, search (field), phone layout below 900 logical px | `01-*.png` |
| Stylus | ✔ virtual `uinput` stylus at 120 Hz (`crates/stylus-inject`): `MotionEvent` tool `Stylus`, pressure 0.25 → 0.85, 1–2 historical samples per event, all passed to nb-ink | `03-encre-stylet.png`, logcat |
| Language | ✔ system language (`LocaleList`) at startup; change in settings (French: "All notes", "today, 08:27", "Uncategorized") | `05-langue-francais.png` |
| System margins | ✔ edge-to-edge imposed by target 35: status and navigation bars read via JNI (`WindowInsets`) | captures |
| TalkBack | ✔ exposed tree (`uiautomator dump`: 21 to 30 nodes, buttons, fields, lists, labels); **TalkBack active**: explore-by-touch on "Settings" then double-tap elsewhere → the Settings sheet opens (AccessKit action → Slint accessible action); speech synthesis triggered | `06`–`08-*.png` |
| Audio | ✔ `RECORD_AUDIO`; AAudio (cpal) capture at 48 kHz; **foreground service** `RecordingService` (generated class) active, `types=0x80` (microphone), notification "Recording in progress"; recording **continues in the background** (0:13 → 0:55 after 12 s on the home screen, `silenced:false`); stop → service stopped, recording (293 KB asset) in the note, play button | `10`, `11-*.png`, `dumpsys` |

Latency measurement (input → submitted frame, `CLOCK_MONOTONIC` from the event to the end of
the frame): displayed in Settings › Measurements and in logcat. On the emulator, with the `input`
tool (one sample per process launch), p50 ≈ 314 ms / p95 ≈ 411 ms: **not significant**
(software emulator, machine loaded by other builds). To be measured on a device.

### Problems found and fixed during the test

* `ANDROID_PLATFORM=26` makes Slint's `build.rs` fail (it looks for `android-26/android.jar`):
  `xtask` passes `ANDROID_JAR`.
* Shader debug information (wgpu in debug): naga writes `OpSource WGSL` (language 10),
  which gfxstream's SPIR-V validator rejects — `vkCreateGraphicsPipelines` never returns
  (ANR). Disabled (`InstanceFlags::DEBUG`) by `request_wgpu_30`.
* Slint 1.18 on Android does not deliver touch moves to `pointer-event`: the hook
  itself sends the moves of a gesture started on the page to the canvas.
* Skia on wgpu does not support GLES ("Unsupported WGPU backend for use with Skia: gl"): no GL
  fallback possible with Slint 1.18; `<files>/gpu` = `gl` is kept for a future version.
* Activity recreated in the same process (Back then relaunch): the activity's JNI reference
  is now replaced (it stayed on the old one, which broke the accessibility bridge);
  verified with the final release APK: Back, relaunch, TalkBack tree present.

### Second pass (November 14, 2026, evening)

| Point | Result | Evidence |
|---|---|---|
| **System back** | ✔ first closes sheet / dialog, popover, page manager, search, text editing, then editor → library; from the library, Android closes the app. **Predictive** back: `android:enableOnBackInvokedCallback="true"` + generated class `BackCallback implements OnBackInvokedCallback`, registered **only** when Dowze Note has something to close (otherwise the system "back to home" animation plays); before Android 13: hook on the Back key in the Slint backend. Race verified: Back 1 s after opening a note → library, no exit | `12-retour-*.png`, logcat |
| **Text input** | ✔ software keyboard (Gboard) when a text box opens; auto-capitalization, composition (underlined in the canvas), space, deletion (by surrounding text and by `KEYCODE_DEL`), French AZERTY keyboard, **accents** ("école" corrected by the keyboard: replacement `e` → `é` replayed in the canvas) | `13-saisie-*.png` |
| Import (picker) | ✔ `ACTION_OPEN_DOCUMENT` with multiple selection: a PDF and a `.ntb` chosen together → two notes; PDF rendered by **pdfium** (library loaded in the process) | `16`, `17`, `18-*.png` |
| Export (creation) | ✔ `ACTION_CREATE_DOCUMENT` → `Untitled note.ntb` (6,361 bytes) written to Downloads | `14`, `15-*.png`, `ls` |
| Share sheet | ✔ chooser with the name and size read from our `FileProvider`; share to **Print**: the spooler reads and displays the 3 pages | `19`, `20-*.png` |
| "Open with Dowze Note" | ✔ from the Files app: Dowze Note offered for the PDF and for the `.ntb`; cold (`getIntent`) and warm (`onNewIntent`), import successful | `21`, `22-*.png` |
| `dowze-note://` link | ✔ `am start -a VIEW -d dowze_note://calendar-connected?status=ok` → Dowze Note directly (no chooser), intent received | logcat |
| System language | ✔ system in `fr-FR` → Dowze Note in French at launch | `24-langue-systeme-fr.png` |
| AAB | ✔ `bundletool validate` (1.18.3): module `base`, `dex/classes.dex`, `lib/arm64-v8a`, `lib/x86_64`, icon; `build-apks --connected-device` + `install-apks`: the app installed from the bundle starts (984 ms to the activity), accessibility tree present | `target/bundletool-validate.log` |
| TalkBack | ✔ **hierarchical** tree: each element under the smallest container (list, list item, group, landmark) that contains its center; a text repeating its button / tab label is removed, as well as the inner field of an input field; label = placeholder text by default; **position-independent identities** (type, id, role, label, rank): scrolling no longer changes nodes | `uiautomator dump`, host tests |

Fixed during this pass:
* the finger only scrolled once a stylus was seen, **even with the Text tool**: it scrolls only
  with a tool that writes or erases;
* the hidden field of the shared editor empties after each input, which Gboard does not follow
  (text sent twice): the mobile window has its **own field** (`ui/mobile.slint`), which keeps
  its text; Rust replays the difference (`dowze_note_android_core::ime::diff`, tested);
* `nb_app` artifact corrupted after a build was stopped (hidden symbol missing at link time):
  targeted deletion of its files, rebuild.

### Third pass (November 14, 2026, night)

| Point | Result | Evidence |
|---|---|---|
| **Test hooks** | compiled only in debug (`cfg(any(debug_assertions, feature = "test-hooks"))`, `test-hooks` feature off by default): accessible click, probe, actions (`dowze-note-action`), WAV microphone, local models folder, detailed logs. Verified with `llvm-strings`: 0 occurrences of `dowze-note-click`, `dowze-note-probe`, `dowze-note-action`, `dowze-note-mic.wav`, `dowze-note-debug`, `dowze-note-models` in the arm64 and x86_64 `.so` files of the release APK (7 in the debug build); only the fallback folder remains if `getFilesDir()` fails. At release APK startup: no active hook | `strings`, logcat |
| **Transcription** | ✔ whisper.cpp **on the CPU**, compiled for `aarch64` and `x86_64-linux-android` (CMake + NDK, `libc++_shared.so` added by `xtask`); model **downloaded at runtime** from Hugging Face into `<cache>/whisper` (`ggml-tiny-q5_1.bin`, 32 MB, SHA-256 verified); a 4.3 s `say` sentence injected as microphone (debug hook) → recording → post-hoc transcription: "L'autise, short, test off, et sa concrète transcription, running Android." (small model, automatically detected language — compare with "Hello. This is a short test of the Dowze Note transcription, running on Android."); Transcription tab and live subtitles wired to the shared screens (banner displayed during capture, live started / stopped with it) | `26-transcription-terminee.png`, `25-sous-titres-direct-bandeau.png`, logcat |
| **Recognition** | ✔ PP-OCRv5 via rten (pure Rust), `recognize-onnx`, `recognize-download`, `plot` features; `ppocr` package installed at runtime into `<cache>/models` (here copied from `DOWZE_NOTE_MODELS_SRC` = `/data/local/tmp/dowze-note-models`, debug; in release, `DOWZE_NOTE_MODELS_BASE` fixed at build time); "HELLO" in uppercase traced with the virtual stylus, select all, **Convert to text** → text block "ELLO" (the H, two spaced vertical strokes, is not recognized) | `27`, `28`, `29-*.png`, logcat |
| **Toolbox and `adb shell input tap`** | **real bug, fixed**: `push_editor` replaced the tools model (`set_tools(ModelRc::new(…))`) on every call, including from frame to frame when the view changes; repeated cells were recreated and an ongoing press lost — only very brief touches (8 ms) worked. A real finger (≈ 100 ms) would have been affected too. The editor models (tools, favorite styles, pages, colors, customization) are now replaced only if their content changes. Verified: `input tap` activates Eraser then Pen | logcat |

Also fixed: `whisper-rs-sys` linked `ggml-blas` based on `cfg!(target_os = "macos")` — the
**host** — when cross-compiling (dependency vendored with a patch, `vendor/whisper-rs-sys`);
target headers passed to bindgen (`BINDGEN_EXTRA_CLANG_ARGS_<cible>`).

### Fourth pass (November 14, 2026, late evening)

| Point | Result | Evidence |
|---|---|---|
| **Graph editor** | ✔ ported to the mobile window (`GraphSheet` in `ui/mobile.slint`, `src/graph.rs`) with the nb-app commands: **Convert → Graph** (`GraphFromSelection`), **Insert → Graph** (`InsertGraph`), **Edit** (`GraphOf` then `UpdateGraph`), preview on each keystroke (`PreviewGraph`), **Rotate** (`RotateGraph`). The `Rg` global and its types come from `apps/dowze-note-desktop/ui/recognize.slint` (relative import, nothing copied). Tablet (≥ 760 px): centered card, form on the left and preview on the right; phone: full screen, preview above the form, bounds fields with the decimal keyboard. System back closes the sheet. A double `RefCell` borrow (the response of `edit` kept in the `if let`) made "Edit" panic: fixed | `31-graphe-tablette.png`, `32-graphe-place.png`, `33-graphe-pivote.png`, `34-graphe-modifier-telephone.png` |
| **Fallback folders** | removed: if `getFilesDir()` / `getCacheDir()` fails, no more fallback to `/data/local/tmp/dowze-note*`; the application displays an error sheet "Storage unavailable" (exception message) and closes when you leave it. Verified with `llvm-strings`: no `/data/local/tmp` string in the release APK's `.so` files | `strings` |
| **Shared interface translations** | desktop screens now translate through the `Tr` global (`Tr.t(clé)`): the Android shell installs `lookup` / `lookup-args` on `nb_app::i18n` and increments `Tr.rev` on language change (`install_tr` in `src/lib.rs`) | French captures |
| **Live subtitles** | host microphone **not used**: `-allow-host-audio` would make the Mac's microphone listen to the room (privacy), and macOS asks `qemu-system` for microphone permission via a window that cannot be accepted without someone in front of the screen. Instead, a host test in `crates/live-check/tests/live_tap.rs`: synthetic audio controller (the factory the debug WAV microphone also uses), recording, `subscribe_pcm()` → `set_live_tap()` → `StartLive`, exactly the order of `audio::attach_tap` / `transcribe::command`; a fake recognizer counts the received samples and returns one word per second. Result: the recognizer receives the PCM blocks and the live subtitle contains the text — **1 passed** (`CARGO_TARGET_DIR=target/host cargo test -p live-check`) | test output |

### Not verified or not done

* **Real device**: latency, real stylus (S Pen, USI), stylus button, displayed tilt,
  real palm, 120 Hz.
* Synthetic input: a few Gboard keys typed at 120 Hz by `uinput` are lost by the
  keyboard (benchmark pace); long-press to choose an accent was not replayed (accents
  were obtained via keyboard correction).
* Scrolling a long list under TalkBack: stable identities tested on the host, not replayed
  with TalkBack (the test library does not overflow the screen).
* Live subtitles with a real microphone (AAudio) and the real model: the wiring is proven on
  the host (PCM tap → live → subtitle), but on the emulator the 4.3 s WAV sentence produced
  no live text (windows too short for the small model, to confirm on a device).
* Recognition model hosting: `DEFAULT_MODELS_BASE` is still an unresolved temporary URL
  (nb-app); set `DOWZE_NOTE_MODELS_BASE` when building the release.
* Learn, synchronization, calendar, subscription: compiled, not wired beyond the shared
  screens.

## What would require Java or a store account

* **Foreground service, document picker return, permissions, sharing**: **no Java**
  — classes generated as bytecode by `dexgen` (see the ADR-001 addendum). If the owner
  considers emitting bytecode to be writing Java, the equivalent minimum would be five classes
  of one to three lines each, all `native`: `DowzeNoteActivity extends NativeActivity`
  (`onActivityResult`, `onRequestPermissionsResult`, `onNewIntent`), `RecordingService extends Service`
  (`onStartCommand`, `onBind`, `onDestroy`), `FileProvider extends ContentProvider` (six methods +
  `onCreate` returning `true`), `NativeRunnable implements Runnable` (`run`), `BackCallback implements OnBackInvokedCallback`
  (`onBackInvoked`) — that is exactly the
  `crates/dowze-note-android-core/src/jclasses.rs` table.
* **Google Play Billing**: no NDK API or public interface outside the Java library
  `com.android.billingclient:billing` (the old AIDL interface is no longer accepted by the Play
  Store). Requires: (1) **a Google Play Console account** (registration fee) with the subscription
  products declared and the app published at least to internal testing; (2) **bundling the Play Billing library**
  (Google bytecode, "Android SDK License", not a permissive license: owner's decision) in `classes.dex`;
  (3) its listeners (`PurchasesUpdatedListener`,
  `BillingClientStateListener`) can be implemented **without Java** via `java.lang.reflect.Proxy` and
  a `NativeInvocationHandler implements InvocationHandler` class generated by `dexgen` (one more
  line in the table). `nb_app::billing` already provides for `StoreKind` Play and store returns.
  Without that, the Stripe flow (Checkout in the browser, `dowze-note://` return) works.
* **System handwriting recognition**: Android has no system handwriting API;
  ML Kit Digital Ink is a proprietary Java/Kotlin library (Google APIs Terms) — **not adopted**.
  The 100% Rust route is `nb-recognize` (PP-OCRv5 via rten, Apache-2.0; `recognize` feature of
  the shell), with models to download on first use.
* **Transcription**: whisper.cpp via `whisper-rs` (`transcribe` feature); requires cmake and the
  NDK C++ toolchain (`whisper-rs-sys` links `c++_shared`, which `xtask` then adds to the APK); no Java.
* **Publication**: Play Console account, upload key (`DOWZE_NOTE_ANDROID_KEYSTORE`), listing and
  declarations (foreground service of type microphone: justification required by Google Play).
