# 第 2 和第 3 阶段总结 — 2026 年 11 月 13 日

[Français](../BILAN_PHASE2_3.md) | [English](../en/BILAN_PHASE2_3.md) | **简体中文**

> 本文是[法语原文](../BILAN_PHASE2_3.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

参考：`docs/PLAN_PRODUCTION.md` §4，第 2 阶段（“音频、搜索、复习”）和第 3 阶段（“同步”）。

## 第 2 阶段 — 现有内容

| 组件 | 文件夹 | 状态 | 验证 |
|---|---|---|---|
| 音频 | `engine/crates/nb-audio` | ✔ Opus（ropus）、symphonia 播放、抗崩溃的 Ogg 写入、cpal 采集、WSOLA 变速、同步回放 | 引擎测试；真实采集未测试 |
| 搜索 | `engine/crates/nb-search` | ✔ tantivy（原生）、自研索引（wasm）、法语重音符号折叠、高亮摘录 | 测试；每次保存和每个远程操作都会更新索引 |
| 复习 | `nb-model`（`Payload::Study`）、`nb-app` | ✔ 卡组、卡片、重来 / 困难 / 良好 / 简单 复习环节、TXT / CSV / `.apkg` 导入（最多 3 000 张卡片）、CSV 导出 | 截图 37、38 |
| 格式 | `engine/crates/nb-ntb` | ✔ Markdown、RTF、文本、页面图像导出；笔记库归档 | 往返 |
| 同步客户端 | `engine/crates/nb-sync`、`nb-proto` | ✔ 状态、待处理操作、对端、只读；默认禁用 | 针对真实服务器的收敛测试 |
| 共享命令 | `engine/crates/nb-app` | ✔ `EditCommand` 层：选择、页面、纸张、布局、工具、图像（8 个手柄的裁剪、旋转、镜像） | 76 项测试，clippy 无警告，wasm |
| **桌面端** | `apps/dowze-note-desktop` | ✔ 标签页和 ⌘K 选择器、第二屏演示、专注模式、打印、PNG/JPEG 导出、取色器和色轮、链接、查找/替换、表格、公式、无页面的正文、我们自己绘制的 12 个页面模板、贴纸、图像 → 墨迹、触控板双指缩放、录音器和音频面板 | `apps/dowze-note-desktop/captures/` 中的 46 张截图 |

## 第 3 阶段 — 同步服务器

`server/`：axum + PostgreSQL 17，与客户端共享协议类型（`nb-proto`）。

- 账户（邮件链接、Apple、Google、通过 OIDC 的 Microsoft）、实时同步（每篇笔记一个 actor）、
  共享、版本历史、评论、配额、接入 Claude API 的 AI 功能（密钥从环境变量读取）。
- **收敛**：三个真实的 `nb-sync` 客户端同时编辑，并伴随断线、重复和乱序 →
  服务器上的文档完全一致。
- **负载**：200 个连接，10 022 次操作/秒，确认延迟 p50 8.1 ms，无拒绝。14 项集成测试。

## 已知差距

- 桌面端：图像始终绘制在墨迹下方；复制粘贴不携带文本块或分组；
  标签页不能用鼠标重新排序；同步仅通过 `ws://`，没有 REST 追赶；仅在无页面时正文可编辑。
- M4A 导出：包含 Opus，而不是 AAC。
- 评论上限：256（方案）对 2 000（API）— 待决定。
- 复制或作为副本恢复会保留原始操作 ID。
- 普通 `.ntb` 会丢失卡组和复习卡片。
- Windows 触控笔输入（`WM_POINTER`）已编写，但从未为 Windows 编译。

## 此处未验证（缺少硬件或账号）

第二屏幕、真实平板或触控笔、真实触控板手势、真实麦克风、打印对话框、真实 IME 输入、
云对象存储、Stripe、App Store、Google Play、日历、Claude API（没有密钥）、Docker 镜像（没有 Docker）。

## 进行中

- Web 和 iPad/iPhone：采用 `nb-app` 的新功能（音频、搜索、复习、同步、编辑）。
- `nb-model`：无撤销记录的提交（替换一个变通方案）、`LogChunk` 中的快照字段、
  两个应用针对真实服务器的端到端测试。
- **第 4 阶段已开始**：转录（whisper）、手写 / OCR / 数学 / 图形、
  Learn（摘要、测验、卡片、Chat、MCP）、YouTube 导入、Office 转换。
