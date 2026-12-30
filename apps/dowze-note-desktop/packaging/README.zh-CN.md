# Dowze Note 桌面版安装包

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

分发脚本（阶段 5）。它们**不包含任何身份或密钥**：所有内容都通过环境变量传入；未设置这些变量时，得到的是未签名安装包（macOS：临时签名），可在本地使用。

| 平台 | 脚本 | 产物 |
|---|---|---|
| macOS | `macos/package.sh [--app DowzeNote.app] [--out dossier]` | `Dowze Note-<v>.dmg`（已签名；若有身份和配置文件则已公证）；Velopack 更新源 `releases/`：`releases.osx[-beta].json`、`Dowze Note-<v>-osx-full.nupkg`（+ delta）、`DowzeNote-osx-Portable.zip`、`DowzeNote-osx-Setup.pkg` |
| Windows | `windows/package.ps1 [-Arch x64\|arm64]` | Velopack：`DowzeNote-win-Setup.exe`（按用户安装到 `%LocalAppData%\Dowze Note`，带有 AUMID 的桌面和开始菜单快捷方式）、`releases.win[-beta].json`、`*.nupkg`；`Dowze Note-<v>-<arch>.msix`（Microsoft Store）基于 `windows/AppxManifest.xml` |
| Linux | `linux/package.sh [appimage] [deb] [velopack]` | `Dowze Note-<v>-x86_64.AppImage`（appimagetool）、`dowze_note_<v>_amd64.deb`（dpkg-deb）、可自更新的 Velopack AppImage 以及 `releases.linux[-beta].json` |
| Flathub | `linux/flatpak/ch.dowzenote.desktop.yml` | `flatpak-builder` 清单（freedesktop 24.08 运行时、稳定版 Rust、vendored cargo 源码） |

Linux 共享文件：`linux/ch.dowzenote.desktop.desktop`（协议 `x-scheme-handler/dowze-note`、`.ntb`、PDF）、`linux/ch.dowzenote.desktop.mime.xml`（`application/x-dowze-note-note`、`*.ntb`）、`linux/ch.dowzenote.desktop.metainfo.xml`（AppStream）。

## 变量

| 变量 | 作用 |
|---|---|
| `DOWZE_NOTE_CHANNEL` | `stable`（默认）或 `beta` → Velopack 通道 `osx`/`win`/`linux` 或 `osx-beta`/`win-beta`/`linux-beta`（与 `dowze_note_sys::update::Channel` 同名） |
| `VPK` | `vpk` 的路径（Velopack CLI，`dotnet tool install -g vpk`，版本与 `velopack` crate 对齐，1.2.161） |
| `DOWZE_NOTE_MACOS_SIGN_IDENTITY` | “Developer ID Application: …”；默认 `-`（临时签名） |
| `DOWZE_NOTE_MACOS_INSTALLER_IDENTITY` | “Developer ID Installer: …”（vpk 的 `.pkg`） |
| `DOWZE_NOTE_NOTARY_PROFILE` | `xcrun notarytool store-credentials` 配置文件（对 app、pkg、DMG 公证） |
| `DOWZE_NOTE_UNIVERSAL=1` | arm64 + x86_64 通用二进制（以及用 `lipo` 合并的 pdfium） |
| `DOWZE_NOTE_WIN_SIGN_PARAMS` | 传给 `vpk --signParams` 的 `signtool` 参数 |
| `DOWZE_NOTE_WIN_TRUSTED_SIGN` | Azure Trusted Signing 元数据（`vpk --azureTrustedSignFile`） |
| `DOWZE_NOTE_MSIX_PUBLISHER`, `DOWZE_NOTE_MSIX_IDENTITY` | 应用商店包身份（Partner Center） |
| `DOWZE_NOTE_MSIX_CERT`, `DOWZE_NOTE_MSIX_CERT_PASSWORD` | 用于从 Store 外加载的 MSIX 的 `.pfx` |
| `DOWZE_NOTE_GPG_KEY` | AppImage 签名 |

## 与 `scripts/bundle-macos.sh` 的关系

`scripts/bundle-macos.sh`（未改动）仍是开发工具：它基于 `target/release/dowze-note` 组装 `DowzeNote.app`（二进制、`Contents/Frameworks` 中的 `libpdfium.dylib`、图标、包含文档类型与麦克风/系统音频授权说明的 `Info.plist`、临时签名）。`macos/package.sh` **会调用它**（或用 `--app` 接收现有 app），然后：

1. 补全 `Info.plist`：`dowze-note://` 协议（`CFBundleURLTypes`）、导出类型 `ch.dowzenote.ntb`、类别、版本；
2. 重新签名（当身份为真实身份时，启用强化运行时并附带 `macos/DowzeNote.entitlements`）；
3. 将 app 交给 `vpk pack`，后者添加 `UpdateMac` 和 `sq.version`（更新所必需）并生成更新源；
4. **从 vpk 输出的 app**（而不是 `bundle-macos.sh` 输出的那个）构建 DMG，否则从 DMG 安装的 app 将无法自我更新。

如果 `bundle-macos.sh` 将来支持该 URL 协议，步骤 1 仍保持幂等（它会替换相应键）。

## 已尝试的内容

* macOS：在本机上运行 `macos/package.sh --app dist/DowzeNote.app`（临时签名、无公证）：`Info.plist` 验证通过，vpk 1.2.161 → `osx` 更新源，DMG 验证通过（`hdiutil verify`），DMG 中的 app 带有 `UpdateMac` 且签名有效（`codesign --verify --deep --strict`）。
* 真实的 Velopack 流程（小型测试二进制）：安装 1.0.0 → 检查本地更新源 → 下载 1.0.1 → 应用并重启 → 1.0.1；`osx-beta` 通道（1.1.0-beta.1）被发现并在下次启动时应用。
* Windows、Linux、Flatpak：**未执行**（没有机器；`vpk [linux]` 需要 `mksquashfs`，缺少 `pwsh`）。仅检查语法（`bash -n`、`xmllint`、YAML 加载）。
