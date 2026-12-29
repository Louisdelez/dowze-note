# 为 Dowze Note 做贡献

[Français](CONTRIBUTING.md) | [English](CONTRIBUTING.en.md) | **简体中文**

> 本文是[法语原文](CONTRIBUTING.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

感谢你对此感兴趣！Dowze Note 以 MIT 许可证发布；提交贡献即表示你同意该贡献也以同一许可证发布。

## 项目规则

1. **100% Rust。** 不使用 Swift、Kotlin、手写 Java 或应用层 JavaScript。唯一例外是已经发布的第三方代码（例如 Slint 的 Java 类）以及 Web 的小型 `.mjs` 启动文件。
2. **净室开发。** 不要添加来自其他笔记应用的任何代码、图像、文本、页面模板或贴纸，也不要添加来自反编译文档的内容。请自行编写文本、绘制资源。
3. **逻辑放在 `engine/crates/nb-app`**，而不是各个应用中。新功能通过 `Command` / `Reply` 变体表达，并在 `engine/crates/nb-app/README.md` 中记录。
4. **协议兼容性**（`nb-proto`）与模型兼容性（`nb-model`）：新增变体放在枚举末尾；不兼容变更需要递增 `PROTOCOL_VERSION`。
5. **所有可见文本都通过 `nb-i18n`**（Fluent 目录位于 `engine/crates/nb-i18n/locales`）。至少补充法语和英语。
6. **依赖项仅使用宽松许可证**（MIT、Apache-2.0、BSD、ISC、Zlib，字体使用 OFL）。
7. **仓库中不得出现机密信息**：API 密钥、凭据和证书均通过环境变量提供。
8. **三语文档。** 法语是基准语言。英文和中文译文放在 README 和 CONTRIBUTING 旁边（`README.en.md`、`README.zh-CN.md`、`CONTRIBUTING.en.md`、`CONTRIBUTING.zh-CN.md`），或放在 `docs/en/` 和 `docs/zh-CN/` 中。修改法语文档时，必须同步更新对应译文，或在合并请求中明确标明尚未翻译。`docs/conformite/` 和 `docs/publication/` 中的文档目前仅提供法语。

## 在发起合并请求之前

```bash
cd engine && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings
cargo check -p nb-app --target wasm32-unknown-unknown
```

并根据你所修改的内容，运行相关应用（`apps/*/README.md`）和服务端（`server/README.md`）的测试。任何可见变更都请附上截图。

## 报告问题

请创建 issue，说明平台、版本、复现步骤以及预期行为。如果是安全漏洞，请不要公开创建 issue，而是私下联系维护者。
