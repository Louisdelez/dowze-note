# Contributing to Dowze Note

[Français](CONTRIBUTING.md) | **English** | [简体中文](CONTRIBUTING.zh-CN.md)

> English translation of the [French original](CONTRIBUTING.md). If there is any discrepancy, the French version prevails.

Thank you for your interest! Dowze Note is released under the MIT license; by submitting a contribution, you agree that it will be published under that same license.

## Project rules

1. **100% Rust.** No Swift, Kotlin, Java or hand-written application JavaScript. The only exceptions are already-published third-party code (for example Slint's Java class) and the small `.mjs` bootstrap files for the Web.
2. **Clean room.** Do not add any code, image, text, page template or sticker from another note-taking application, or documents resulting from decompiling them. Write your own text and draw your own assets.
3. **Logic lives in `engine/crates/nb-app`**, not in the applications. A new feature is expressed through `Command` / `Reply` variants documented in `engine/crates/nb-app/README.md`.
4. **Protocol compatibility** (`nb-proto`) and model compatibility (`nb-model`): new variants go at the end of enums; a breaking change increments `PROTOCOL_VERSION`.
5. **All visible text goes through `nb-i18n`** (Fluent catalogs in `engine/crates/nb-i18n/locales`). Add at least French and English.
6. **Permissively licensed dependencies only** (MIT, Apache-2.0, BSD, ISC, Zlib, OFL for fonts).
7. **No secrets in the repository**: API keys, credentials and certificates come from environment variables.
8. **Trilingual documentation.** French is the reference language. English and Chinese translations live alongside READMEs and CONTRIBUTING (`README.en.md`, `README.zh-CN.md`, `CONTRIBUTING.en.md`, `CONTRIBUTING.zh-CN.md`) or in `docs/en/` and `docs/zh-CN/`. Any change to a French document must be reflected in its translations, or clearly flagged as not yet translated in the pull request. Documents in `docs/conformite/` and `docs/publication/` are currently available in French only.

## Before opening a pull request

```bash
cd engine && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings
cargo check -p nb-app --target wasm32-unknown-unknown
```

and, depending on what you touched, the tests for the relevant application (`apps/*/README.md`) and the server (`server/README.md`). Attach a screenshot for any visible change.

## Reporting an issue

Open an issue specifying the platform, version, steps to reproduce, and what you expected. For a security vulnerability, do not open a public issue: contact the maintainers privately.
