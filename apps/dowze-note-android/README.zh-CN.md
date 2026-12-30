# Dowze Note Android 版

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

Dowze Note 的 Android 外壳，**100% Rust**：我们没有写任何一行 Java 或 Kotlin，也没有
Gradle。界面决策：`docs/adr/ADR-001-interface.md` 中的“Android 附录”一节。

| 层 | 选择 |
|---|---|
| 界面 | Slint 1.18.1（wgpu 30 上的 Skia），基于 `android-activity` 0.6（`NativeActivity`），在移动窗口中**与桌面端相同的界面**（`apps/dowze-note-desktop/ui/*.slint`）（`ui/mobile.slint`：手机上的紧凑笔记库、操作面板、设置、带 `AboutSlint` 的“关于”） |
| 逻辑 | `nb-app`（笔记库、编辑器、工具箱、页面、PDF、tantivy 搜索、音频、**whisper.cpp 转录**、**PP-OCRv5 识别**、图表、同步、日历、订阅、Learn、i18n） |
| 页面 | `nb-render` 通过 `nb_app::canvas::CanvasView`，绘制在与 Slint 共享的 wgpu 纹理中（Vulkan；没有 Vulkan 驱动时由 wgpu 使用 GLES） |
| 触控笔 | 原始 `MotionEvent`（压力、倾斜、方向、工具类型、历史采样、悬停、按键 / 橡皮擦），通过添加到 Slint Android 后端（`vendor/`）的钩子获得；由 `nb_ink::touch::PalmRejection` 拒绝手掌；双指捏合缩放 |
| TalkBack | Slint 元素树（`ElementHandle`）→ AccessKit → `accesskit_android`（AccessKit 项目的预编译 Java 类，加载到内存中）；触摸探索被中继 |
| Android（JNI，crate `jni`） | 文档选择与创建（Storage Access Framework）、通过描述符读写、分享面板、运行时权限、前台录音服务、系统语言、`dowze-note://` 链接以及用 Dowze Note 打开的文件 |
| Android 要求的 Java 类 | **由 Rust 生成 DEX 字节码**（`crates/dexgen`，表位于 `crates/dowze-note-android-core/src/jclasses.rs`）；所有方法体都是注册在 `JNI_OnLoad` 中的 Rust `native` 方法 |
| 构建 | `cargo xtask`（Rust）：按 ABI 的库、`classes.dex`、生成的清单、用 Rust 绘制的图标、`aapt2`、`zipalign`、`apksigner`；protobuf 格式的 AAB |

## 目录结构

```
apps/dowze-note-android/
  Cargo.toml                 独立工作区（+ Slint 后端的 [patch]）
  ui/mobile.slint            移动窗口；导入 ../../dowze-note-desktop/ui/*.slint
  crates/dexgen/             DEX 035 写入器（文件头、排序池、代码、map、Adler-32、SHA-1）
  crates/dowze-note-android-core/ 在宿主机上测试的逻辑：Java 类（数据）、清单、
                             MotionEvent → RawTouch、AccessKit 树、语言、MIME
  crates/dowze-note-android/      `libdowze_note_android.so` 库
    src/lib.rs               android_main、平台适配层
    src/app.rs               状态、Slint 视图、画布渲染、输入、延迟
    src/wire.rs              Slint 全局对象的回调（Lib、Ui、Ed、Au、Droid）
    src/input.rs             MotionEvent 钩子、手掌拒绝、捏合、悬停
    src/a11y.rs              TalkBack 桥接
    src/audio.rs             nb-audio（通过 cpal 的 AAudio）、权限、前台服务
    src/files.rs             导入 / 导出 / 分享
    src/droid/               JNI：全局对象、原生方法、SAF、服务
    src/graph.rs             图表编辑器（转换 / 插入 / 编辑 / 旋转）
  crates/live-check/         宿主机测试：PCM 取样 → 实时转录（nb-app）
  vendor/                    修正过的 Slint 1.18.1 Android 后端（见 vendor/README.md）
  xtask/                     构建（APK、AAB、安装、截图）
  captures/                  模拟器截图
```

## 构建和运行

前置条件：Rust ≥ 1.92，带有 `aarch64-linux-android` 和 `x86_64-linux-android`；Android SDK
（`ANDROID_HOME`，默认 `~/Library/Android/sdk`），包含 `platforms;android-35`、`build-tools;35.0.0`、
`ndk;27.2.12479018`；JDK 17（`JAVA_HOME`，默认 `/usr/local/opt/openjdk@17`）——Slint 的
Android 后端（它会编译自己的 Java 文件）和 `apksigner` 都要求它；pdfium：
`engine/crates/nb-pdf/scripts/fetch-pdfium.sh android-arm64` 和 `android-x64`。

```sh
cd apps/dowze-note-android
cargo test -p dexgen -p dowze-note-android-core -p xtask   # 宿主机测试
cargo xtask apk --abi x86_64                          # 用于模拟器的调试 APK
cargo xtask apk --release                             # arm64-v8a + x86_64（密钥：见下文）
cargo xtask aab --release                             # Android App Bundle
cargo xtask install && cargo xtask run                # 模拟器或设备（adb）
cargo xtask shot 01-bibliotheque                      # 截图 → captures/
```

生产签名：`DOWZE_NOTE_ANDROID_KEYSTORE`、`DOWZE_NOTE_ANDROID_KEY_ALIAS`，以及密码放在
`DOWZE_NOTE_ANDROID_KEYSTORE_PASS` 中（由 `apksigner` 从环境变量读取）。没有这些变量时使用
SDK 的调试密钥（会显示警告）。

模拟器（Intel Mac，Hypervisor.framework）：

```sh
sdkmanager "emulator" "system-images;android-35;google_apis;x86_64"
# AVD“encre35”（1600×2560 平板，320 ppi）：~/.android/avd/encre35.avd/config.ini
emulator -avd encre35 -no-window -gpu host -no-snapshot
```

## 权限（生成的清单）

`INTERNET`、`ACCESS_NETWORK_STATE`、`RECORD_AUDIO`（首次录音时请求）、
`FOREGROUND_SERVICE` + `FOREGROUND_SERVICE_MICROPHONE`（服务 `RecordingService`，类型
`microphone`）、`POST_NOTIFICATIONS`（Android 13+，与麦克风一起请求）、`WAKE_LOCK`。
意图过滤器：启动器、`dowze-note://`、PDF（`content:`/`file:`）、`.ntb`
（`application/octet-stream`，路径模式 `.ntb`）、分享到 Dowze Note（PDF、图片）。
提供者 `dev.dowzenote.android.files`（不导出，`grantUriPermissions`）用于分享面板。

## 在模拟器上验证（2026 年 11 月 14 日）

Android 15 模拟器（API 35，`google_apis`，x86_64，1600×2560 平板，320 ppi），运行在 Intel Mac 上
（Hypervisor.framework），GPU `-gpu host`（gfxstream → Metal）。截图位于 `captures/`。

| 功能 | 结果 | 证据 |
|---|---|---|
| 由 `dexgen` 生成的类 | ✔ ART 加载 `DowzeNoteActivity`；其静态初始化器加载 `libdowze_note_android.so`（`nativeloader … caller=base.apk : ok`），`JNI_OnLoad` 注册原生方法 | logcat |
| 启动 | ✔ `am start -W`：到 Activity 耗时 2.2 秒；首帧在 `android_main` 后约 1.9 秒（release APK） | logcat |
| 渲染 | ✔ Slint（wgpu/Vulkan 上的 Skia）+ 共享纹理中的 `nb-render` 页面，4× MSAA | `02-editeur*.png` |
| 笔记库 | ✔ 创建、打开、跨启动的 SQLite 持久化、缩略图、集合、搜索（字段）、900 逻辑像素以下的手机布局 | `01-*.png` |
| 触控笔 | ✔ 120 Hz 虚拟 `uinput` 触控笔（`crates/stylus-inject`）：`MotionEvent` 工具 `Stylus`，压力 0.25 → 0.85，每个事件 1–2 个历史采样，全部传给 nb-ink | `03-encre-stylet.png`、logcat |
| 语言 | ✔ 启动时使用系统语言（`LocaleList`）；在设置中切换（法语：“所有笔记”、“今天，08:27”、“未分类”） | `05-langue-francais.png` |
| 系统边距 | ✔ 目标 35 强制边到边：通过 JNI 读取状态栏和导航栏（`WindowInsets`） | 截图 |
| TalkBack | ✔ 暴露的树（`uiautomator dump`：21 到 30 个节点，按钮、字段、列表、标签）；**TalkBack 激活**：在“设置”上触摸探索，然后在别处双击 → 打开设置面板（AccessKit 动作 → Slint 无障碍动作）；触发语音合成 | `06`–`08-*.png` |
| 音频 | ✔ `RECORD_AUDIO`；AAudio（cpal）48 kHz 采集；**前台服务** `RecordingService`（生成的类）处于活动状态，`types=0x80`（麦克风），通知“正在录音”；录音**在后台继续**（在主屏幕上停留 12 秒后 0:13 → 0:55，`silenced:false`）；停止 → 服务停止，笔记中包含录音（293 KB 资源）、播放按钮 | `10`、`11-*.png`、`dumpsys` |

延迟测量（输入 → 已提交帧，使用 `CLOCK_MONOTONIC`，从事件到帧结束）：显示在设置 › 测量值和
logcat 中。在模拟器上使用 `input` 工具（每次进程启动一个样本），p50 ≈ 314 ms / p95 ≈ 411 ms：
**不具统计意义**（软件模拟器，机器同时运行其他编译任务）。需在真实设备上测量。

### 测试期间发现并修复的问题

* `ANDROID_PLATFORM=26` 会导致 Slint 的 `build.rs` 失败（它查找 `android-26/android.jar`）：
  `xtask` 会传入 `ANDROID_JAR`。
* 着色器调试信息（调试版 wgpu）：naga 写入 `OpSource WGSL`（语言 10），
  gfxstream 的 SPIR-V 验证器会拒绝它——`vkCreateGraphicsPipelines` 永不返回
  （ANR）。由 `request_wgpu_30` 关闭（`InstanceFlags::DEBUG`）。
* Android 上的 Slint 1.18 不会将触摸移动传给 `pointer-event`：钩子自己
  将从页面开始的移动发送给画布。
* wgpu 上的 Skia 不支持 GLES（“Unsupported WGPU backend for use with Skia: gl”）：Slint 1.18
  无法回退到 GL；`<files>/gpu` = `gl` 留待未来版本使用。
* Activity 在同一进程中重建（返回后重新启动）：Activity 的 JNI 引用
  现在会被替换（之前一直保留旧引用，导致无障碍桥失效）；
  已用最终 release APK 验证：返回、重新启动后 TalkBack 树存在。

### 第二遍（2026 年 11 月 14 日，晚上）

| 检查点 | 结果 | 证据 |
|---|---|---|
| **系统返回** | ✔ 先关闭面板 / 对话框、弹出框、页面管理器、搜索、文本编辑，然后是编辑器 → 笔记库；在笔记库中，Android 关闭应用。**预测性返回**：`android:enableOnBackInvokedCallback="true"` + 生成的类 `BackCallback implements OnBackInvokedCallback`，**仅在** Dowze Note 有内容可关闭时注册（否则播放系统的“返回主屏幕”动画）；Android 13 之前：在 Slint 后端中挂接返回键。竞态已验证：打开笔记 1 秒后返回 → 进入笔记库，未退出 | `12-retour-*.png`、logcat |
| **文本输入** | ✔ 打开文本框时弹出软键盘（Gboard）；自动大写、组合（在画布中带下划线）、空格、删除（通过周围文本和 `KEYCODE_DEL`）、法语 AZERTY 键盘、**重音**（“école”由键盘纠正：替换 `e` → `é` 在画布中重放） | `13-saisie-*.png` |
| 导入（选择器） | ✔ 支持多选的 `ACTION_OPEN_DOCUMENT`：同时选择 PDF 和 `.ntb` → 两条笔记；PDF 由 **pdfium** 渲染（库加载到进程中） | `16`、`17`、`18-*.png` |
| 导出（创建） | ✔ `ACTION_CREATE_DOCUMENT` → `Untitled note.ntb`（6,361 字节）写入“下载” | `14`、`15-*.png`、`ls` |
| 分享面板 | ✔ 选择器显示从我们的 `FileProvider` 读取的名称和大小；分享到**打印**：后台打印程序读取并显示 3 页 | `19`、`20-*.png` |
| “用 Dowze Note 打开” | ✔ 在“文件”应用中：PDF 和 `.ntb` 都会提供 Dowze Note 选项；冷启动（`getIntent`）和热启动（`onNewIntent`）导入均成功 | `21`、`22-*.png` |
| `dowze-note://` 链接 | ✔ `am start -a VIEW -d dowze_note://calendar-connected?status=ok` → 直接进入 Dowze Note（无选择器），收到意图 | logcat |
| 系统语言 | ✔ 系统为 `fr-FR` → Dowze Note 启动时为法语 | `24-langue-systeme-fr.png` |
| AAB | ✔ `bundletool validate`（1.18.3）：模块 `base`、`dex/classes.dex`、`lib/arm64-v8a`、`lib/x86_64`、图标；`build-apks --connected-device` + `install-apks`：从 bundle 安装的应用可以启动（到 Activity 耗时 984 ms），无障碍树存在 | `target/bundletool-validate.log` |
| TalkBack | ✔ **分层**树：每个元素位于包含其中心的最小容器（列表、列表项、组、地标）之下；与按钮 / 标签页标签重复的文本会被移除，输入框的内部字段也会被移除；默认以占位文本作为标签；**与位置无关的标识**（类型、id、角色、标签、排名）：滚动不再改变节点 | `uiautomator dump`、宿主机测试 |

本次修复：
* 看到触控笔后手指只能滚动，**即使使用文本工具**：现在只有书写或擦除工具才会滚动；
* 共享编辑器的隐藏字段在每次输入后清空，Gboard 跟不上（文本重复发送）：移动窗口有**自己的字段**
  （`ui/mobile.slint`），保留其文本；Rust 重放差异（`dowze_note_android_core::ime::diff`，已测试）；
* 构建停止后 `nb_app` 产物损坏（链接时缺少隐藏符号）：有针对性删除其文件后重新构建。

### 第三遍（2026 年 11 月 14 日，夜间）

| 检查点 | 结果 | 证据 |
|---|---|---|
| **测试钩子** | 仅在调试版编译（`cfg(any(debug_assertions, feature = "test-hooks"))`，`test-hooks` 功能默认关闭）：无障碍点击、探针、动作（`dowze-note-action`）、WAV 麦克风、本地模型文件夹、详细日志。用 `llvm-strings` 验证：release APK 的 arm64 和 x86_64 `.so` 中 `dowze-note-click`、`dowze-note-probe`、`dowze-note-action`、`dowze-note-mic.wav`、`dowze-note-debug`、`dowze-note-models` 出现 0 次（调试版中 7 次）；仅在 `getFilesDir()` 失败时保留备用文件夹。启动 release APK 时：无活动钩子 | `strings`、logcat |
| **转录** | ✔ whisper.cpp **在 CPU 上**运行，为 `aarch64` 和 `x86_64-linux-android` 编译（CMake + NDK，`libc++_shared.so` 由 `xtask` 添加）；模型**在运行时下载**，从 Hugging Face 下载到 `<cache>/whisper`（`ggml-tiny-q5_1.bin`，32 MB，已验证 SHA-256）；4.3 秒的 `say` 句子作为麦克风注入（调试钩子）→ 录音 → 事后转录：“L'autise, short, test off, et sa concrète transcription, running Android.”（小型模型，自动检测语言——可与“Hello. This is a short test of the Dowze Note transcription, running on Android.”对比）；转录标签页和实时字幕接入共享界面（采集期间显示横幅，实时字幕随采集开始 / 停止） | `26-transcription-terminee.png`、`25-sous-titres-direct-bandeau.png`、logcat |
| **识别** | ✔ 通过 rten（纯 Rust）运行 PP-OCRv5，功能 `recognize-onnx`、`recognize-download`、`plot`；运行时将 `ppocr` 包安装到 `<cache>/models`（此处从 `DOWZE_NOTE_MODELS_SRC` = `/data/local/tmp/dowze-note-models` 复制，调试用；正式版在构建时固定 `DOWZE_NOTE_MODELS_BASE`）；用虚拟触控笔书写大写“HELLO”，全选，**转换为文本** → 文本块“ELLO”（H 的两条竖线距离太远，无法识别） | `27`、`28`、`29-*.png`、logcat |
| **工具箱和 `adb shell input tap`** | **真实缺陷，已修复**：`push_editor` 每次调用都会替换工具模型（`set_tools(ModelRc::new(…))`），包括视图变化时逐帧调用；重复的单元格被重新创建，正在进行的按压丢失——只有非常短暂的触摸（8 ms）能通过。真实手指（≈ 100 ms）也会受影响。编辑器模型（工具、常用样式、页面、颜色、自定义）现在仅在其内容变化时才替换。已验证：`input tap` 激活橡皮擦然后激活钢笔 | logcat |

还修复了：`whisper-rs-sys` 在交叉编译时根据 `cfg!(target_os = "macos")`——**宿主机**——链接
`ggml-blas`（依赖已随补丁内置，`vendor/whisper-rs-sys`）；将目标头文件传给 bindgen
（`BINDGEN_EXTRA_CLANG_ARGS_<cible>`）。

### 第四遍（2026 年 11 月 14 日，深夜）

| 检查点 | 结果 | 证据 |
|---|---|---|
| **图表编辑器** | ✔ 移植到移动窗口（`ui/mobile.slint` 中的 `GraphSheet`，`src/graph.rs`），使用 nb-app 的命令：**转换 → 图表**（`GraphFromSelection`）、**插入 → 图表**（`InsertGraph`）、**编辑**（`GraphOf` 然后 `UpdateGraph`）、每次按键实时预览（`PreviewGraph`）、**旋转**（`RotateGraph`）。`Rg` 全局对象及其类型来自 `apps/dowze-note-desktop/ui/recognize.slint`（相对导入，没有复制代码）。平板（≥ 760 px）：居中卡片，左侧表单、右侧预览；手机：全屏，预览在表单上方，边界字段使用小数键盘。系统返回关闭面板。双重 `RefCell` 借用（`edit` 的响应保留在 `if let` 中）会导致“编辑”崩溃：已修复 | `31-graphe-tablette.png`、`32-graphe-place.png`、`33-graphe-pivote.png`、`34-graphe-modifier-telephone.png` |
| **备用文件夹** | 已移除：如果 `getFilesDir()` / `getCacheDir()` 失败，不再回退到 `/data/local/tmp/dowze-note*`；应用会显示错误面板“存储不可用”（异常消息），离开时关闭。用 `llvm-strings` 验证：release APK 的 `.so` 中没有 `/data/local/tmp` 字符串 | `strings` |
| **共享界面翻译** | 桌面界面现在通过全局 `Tr`（`Tr.t(clé)`）翻译：Android 外壳在 `nb_app::i18n` 上安装 `lookup` / `lookup-args`，并在切换语言时递增 `Tr.rev`（`src/lib.rs` 中的 `install_tr`） | 法语截图 |
| **实时字幕** | **未使用**宿主机麦克风：`-allow-host-audio` 会让 Mac 的麦克风监听房间（隐私问题），而且 macOS 会通过一个需要有人在屏幕前才能接受的窗口向 `qemu-system` 请求麦克风权限。取而代之，在宿主机上测试 `crates/live-check/tests/live_tap.rs`：合成音频控制器（调试 WAV 麦克风也使用同一工厂）、录音、`subscribe_pcm()` → `set_live_tap()` → `StartLive`，顺序与 `audio::attach_tap` / `transcribe::command` 完全一致；假识别器统计收到的样本并每秒返回一个词。结果：识别器收到 PCM 块，实时字幕包含文本——**1 passed**（`CARGO_TARGET_DIR=target/host cargo test -p live-check`） | 测试输出 |

### 未验证或未完成

* **真实设备**：延迟、真实触控笔（S Pen、USI）、触控笔按键、显示倾斜、真实手掌、120 Hz。
* 合成输入：通过 `uinput` 以 120 Hz 输入的少数 Gboard 按键会被键盘丢失（基准测试节奏）；通过长按选择重音未重放（重音通过键盘纠错获得）。
* 在 TalkBack 下滚动长列表：稳定标识已在宿主机上测试，未用 TalkBack 重放（测试笔记库不超过屏幕）。
* 使用真实麦克风（AAudio）和真实模型的实时字幕：链路已在宿主机上证明（PCM 取样 → 实时 → 字幕），但在模拟器上 4.3 秒的 WAV 句子未产生任何实时文本（窗口对小型模型太短，需在设备上确认）。
* 识别模型托管：`DEFAULT_MODELS_BASE` 仍是未确定的临时 URL（nb-app）；构建正式版时设置 `DOWZE_NOTE_MODELS_BASE`。
* Learn、同步、日历、订阅：已编译，但除共享界面外未接入。

## 需要 Java 或商店账户的部分

* **前台服务、文档选择器返回、权限、分享**：**没有 Java**——由 `dexgen` 生成字节码类（见 ADR-001 附录）。如果所有者认为生成字节码等同于编写 Java，等价的最小方案是五个一至三行的类，全部为 `native`：`DowzeNoteActivity extends NativeActivity`（`onActivityResult`、`onRequestPermissionsResult`、`onNewIntent`）、`RecordingService extends Service`（`onStartCommand`、`onBind`、`onDestroy`）、`FileProvider extends ContentProvider`（六个方法 + 返回 `true` 的 `onCreate`）、`NativeRunnable implements Runnable`（`run`）、`BackCallback implements OnBackInvokedCallback`（`onBackInvoked`）——这正是 `crates/dowze-note-android-core/src/jclasses.rs` 中的表。
* **Google Play Billing**：除了 Java 库 `com.android.billingclient:billing` 之外，没有 NDK API 或公共接口（Play Store 不再接受旧的 AIDL 接口）。需要：(1) **Google Play Console 账户**（注册费用），声明订阅产品并至少发布到内部测试；(2) 在 `classes.dex` 中**嵌入 Play Billing 库**（Google 字节码，“Android SDK License”，不是宽松许可证：由所有者决定）；(3) 其监听器（`PurchasesUpdatedListener`、`BillingClientStateListener`）可以**不用 Java** 实现，通过 `java.lang.reflect.Proxy` 和由 `dexgen` 生成的 `NativeInvocationHandler implements InvocationHandler` 类（表中再加一行）。`nb_app::billing` 已经预留了 `StoreKind` Play 和商店返回。没有它，Stripe 流程（浏览器中的 Checkout、`dowze-note://` 返回）可以正常工作。
* **系统手写识别**：Android 没有系统手写 API；ML Kit Digital Ink 是专有的 Java/Kotlin 库（Google APIs Terms）——**未采用**。100% Rust 的路线是 `nb-recognize`（通过 rten 的 PP-OCRv5，Apache-2.0；外壳的 `recognize` 功能），模型在首次使用时下载。
* **转录**：通过 `whisper-rs` 使用 whisper.cpp（`transcribe` 功能）；需要 cmake 和 NDK 的 C++ 工具链（`whisper-rs-sys` 链接 `c++_shared`，`xtask` 会将其添加到 APK）；不需要 Java。
* **发布**：Play Console 账户、上传密钥（`DOWZE_NOTE_ANDROID_KEYSTORE`）、商店信息和声明（麦克风类型的前台服务：Google Play 要求提供理由）。
