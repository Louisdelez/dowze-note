# 第 4 至第 7 阶段总结 — 2026 年 11 月 14 日

[Français](../BILAN_PHASES_4_7.md) | [English](../en/BILAN_PHASES_4_7.md) | **简体中文**

> 本文是[法语原文](../BILAN_PHASES_4_7.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

参考：`docs/PLAN_PRODUCTION.md` §4。第 0 至第 3 阶段：见 `BILAN_PHASE0.md`、`BILAN_PHASE1.md`、`BILAN_PHASE2_3.md`。
所有者的规则：所有平台 **100% Rust**（ADR-001）。

## 待测试的交付物

| 平台 | 文件 | 状态 |
|---|---|---|
| macOS | `dist/DowzeNote.app` | 已构建，可启动；已在此 Mac 上测试 |
| Android | `dist/DowzeNote-Android.apk`（90 MB）、`dist/DowzeNote-Android.aab` | 在模拟器（Android 15）中测试；AAB 已通过 bundletool 验证 |
| Web / PWA | `apps/dowze-note-web`（`build.sh`） | 已在无头 Chromium 和内置浏览器中测试 |
| iPad / iPhone | `apps/dowze-note-ios` | 可为 3 个目标编译，55 项测试；**从未启动（没有 Xcode）** |
| Windows / Linux | `apps/dowze-note-desktop` | 仅编译验证（没有机器） |
| 服务器 | `server/` | 12 项单元测试 + 42 项集成测试，两个应用的端到端测试 |

## 第 4 阶段 — 智能

| 功能 | 位置 | 状态 |
|---|---|---|
| 事后和实时转录 | `nb-transcribe`（whisper.cpp） | 错误率约 10%（法语）/ 6%（英语）（base 模型，合成语音）；通过 PCM 采集的输入延迟 13 ms |
| 手写识别 | `nb-recognize` | Apple Vision（Mac、iPad）、Windows Ink（未启动）、其他平台使用开源的 PP-OCRv5；用于搜索的单词 ↔ 笔画关联 |
| PDF 和图像 OCR | `nb-recognize` | Vision；PP-OCRv5：印刷体法语/德语/波兰语/土耳其语/俄语 0% 错误；旋转页面已校正 |
| 数学 → LaTeX | Pix2Text MFR | 10 个公式中 6 个完全正确（合成测试） |
| 图形 | `nb-plot` + `nb-model` 中的图形块 | 根、极值、交点、π；矢量 PDF 导出 |
| Learn 和 Chat | `server/src/ai`、`nb-app` learn | 摘要、测验、记忆卡片、“Finish my notes”、带工具审批的 Chat、回答举报；**从未用真实密钥调用** |
| MCP 连接器 | `server/src/mcp.rs` | OAuth + PKCE，显式同意 |
| YouTube 导入、Office 转换 | 服务器 | 官方字幕；此处没有 LibreOffice（用替代品测试） |

## 第 5 阶段 — 会议和日历

- **日历**（`nb-calendar` + 服务器）：Google、Microsoft、ICS；事件时区中的重复规则；提醒卡片；每门课程一个文件夹，每次课一篇笔记；通过 AI 导入教学大纲。
- **电脑系统声音**（`nb-audio`）：Core Audio / ScreenCaptureKit 进程采集（Mac）、WASAPI（Windows）、PipeWire（Linux）；与麦克风混音并校正漂移。**未验证**：此 Mac 上未授予 macOS 权限。
- **系统服务**（`dowze-note-sys`）：菜单栏、登录时启动、保持唤醒、通知、Velopack 更新（在本地更新源上端到端测试）、单实例、`dowze-note://` 链接。
- **安装程序**：已生成 Mac DMG；Windows（Setup + MSIX）和 Linux（AppImage、.deb、Flatpak）脚本已编写，未运行。

## 第 6 阶段 — 订阅、教育、管理

- 服务端的**统一权限服务**：Stripe、App Store（StoreKit）、Google Play；一次购买即可解锁所有平台；试用、按比例计费、宽限期、退款。
- **组织**：按席位授权的许可、管理控制台、OIDC SSO（不支持 SAML）、托管配置（ADMX、.mobileconfig、Android）。
- **方案名称**根据标识符本地化；在每次达到限制时建议最小方案。
- **未验证**：没有真实的 Stripe、Apple 或 Google 账户。

## 第 7 阶段 — 收尾

- **语言**：23 种语言，4 个应用中的所有文本都经过 `nb-i18n`（Fluent）。法语和英语已审校；**其余 21 种是自动生成的草稿**。
- **Web 无障碍**：axe-core 从 771 个问题降至 30 个屏幕上的 0 个；完整键盘操作；AA 对比度；200% 文本缩放。Android：Rust 中的 TalkBack 桥接。未用真实屏幕阅读器测试。
- **合规**：数据导出和删除、年龄门槛、学校管理的账户、法语/英语隐私政策、App Store / Play 回复、DPA 模板（`docs/conformite/`）。**未进行任何法律审阅。**
- **商店**：法语/英语商店页面和检查清单（`docs/publication/`）；Sign in with Apple、账户删除、AI 同意、iOS 隐私清单。

## 同步（在这些阶段期间完成）

笔记库（文件夹、重命名、回收站、文件夹恢复）、附件（图像、PDF、音频、断线后恢复）、服务器端复制、实时通知、恢复时清除错误、无冲突的临时 ID。`nb-model` 中修复了重大撤销 bug（256 个随机序列）。

## 没有你会受阻

1. **Xcode**（运行 iPad / iPhone）和一台 **iPad + Apple Pencil**。
2. 一台真实的 **Android 手机**（延迟、触控笔、麦克风、实时字幕）。
3. **Windows** 和 **Linux** 机器。
4. **AI 提供商密钥**（或“使用自己的密钥”模式，待决定）。
5. **Apple Developer**、**Google Play Console**、**Stripe** 账户。
6. **域名**（服务器、电子邮件、Flathub）和用于识别的**模型托管**（`DOWZE_NOTE_MODELS_BASE`）。
7. 21 种语言的**母语审校者**；负责隐私和 AI 提供商选择的**律师**。

## 待决定事项

- AI 的“使用自己的 API 密钥”模式（DeepSeek、OpenAI、Anthropic、Mistral、本地 AI）— 尚未开始。
- 项目模式：仅开源，还是提供付费服务（这会改变谁对数据负责）。
- Google Play Billing：包含 Google 的库（非自由许可证），还是仅限 Stripe。
