# Dowze Note packages for desktop

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

Distribution scripts (phase 5). They contain **no identity or secret**: everything goes through
environment variables; without them, you get unsigned packages (macOS: ad hoc signature), usable
locally.

| Platform | Script | Product |
|---|---|---|
| macOS | `macos/package.sh [--app DowzeNote.app] [--out dossier]` | `Dowze Note-<v>.dmg` (signed, notarized if identity + profile); Velopack feed `releases/`: `releases.osx[-beta].json`, `Dowze Note-<v>-osx-full.nupkg` (+ delta), `DowzeNote-osx-Portable.zip`, `DowzeNote-osx-Setup.pkg` |
| Windows | `windows/package.ps1 [-Arch x64\|arm64]` | Velopack: `DowzeNote-win-Setup.exe` (per-user install in `%LocalAppData%\Dowze Note`, Desktop + Start shortcuts with AUMID), `releases.win[-beta].json`, `*.nupkg`; `Dowze Note-<v>-<arch>.msix` (Microsoft Store) based on `windows/AppxManifest.xml` |
| Linux | `linux/package.sh [appimage] [deb] [velopack]` | `Dowze Note-<v>-x86_64.AppImage` (appimagetool), `dowze_note_<v>_amd64.deb` (dpkg-deb), self-updating Velopack AppImage + `releases.linux[-beta].json` |
| Flathub | `linux/flatpak/ch.dowzenote.desktop.yml` | `flatpak-builder` manifest (freedesktop 24.08 runtime, stable Rust, vendored cargo sources) |

Shared Linux files: `linux/ch.dowzenote.desktop.desktop` (scheme `x-scheme-handler/dowze-note`,
`.ntb`, PDF), `linux/ch.dowzenote.desktop.mime.xml` (`application/x-dowze-note-note`, `*.ntb`),
`linux/ch.dowzenote.desktop.metainfo.xml` (AppStream).

## Variables

| Variable | Role |
|---|---|
| `DOWZE_NOTE_CHANNEL` | `stable` (default) or `beta` → Velopack channels `osx`/`win`/`linux` or `osx-beta`/`win-beta`/`linux-beta` (same names as `dowze_note_sys::update::Channel`) |
| `VPK` | path to `vpk` (Velopack CLI, `dotnet tool install -g vpk`, version aligned with the `velopack` crate, 1.2.161) |
| `DOWZE_NOTE_MACOS_SIGN_IDENTITY` | "Developer ID Application: …"; default `-` (ad hoc) |
| `DOWZE_NOTE_MACOS_INSTALLER_IDENTITY` | "Developer ID Installer: …" (vpk's `.pkg`) |
| `DOWZE_NOTE_NOTARY_PROFILE` | `xcrun notarytool store-credentials` profile (notarization of app, pkg, DMG) |
| `DOWZE_NOTE_UNIVERSAL=1` | universal arm64 + x86_64 binary (and pdfium merged with `lipo`) |
| `DOWZE_NOTE_WIN_SIGN_PARAMS` | `signtool` parameters passed to `vpk --signParams` |
| `DOWZE_NOTE_WIN_TRUSTED_SIGN` | Azure Trusted Signing metadata (`vpk --azureTrustedSignFile`) |
| `DOWZE_NOTE_MSIX_PUBLISHER`, `DOWZE_NOTE_MSIX_IDENTITY` | Store package identity (Partner Center) |
| `DOWZE_NOTE_MSIX_CERT`, `DOWZE_NOTE_MSIX_CERT_PASSWORD` | `.pfx` for an MSIX sideloaded outside the Store |
| `DOWZE_NOTE_GPG_KEY` | AppImage signing |

## Relationship with `scripts/bundle-macos.sh`

`scripts/bundle-macos.sh` (unchanged) remains the development tool: it assembles `DowzeNote.app`
from `target/release/dowze-note` (binary, `libpdfium.dylib` in `Contents/Frameworks`, icon,
`Info.plist` with document types and microphone / system audio permission strings, ad hoc
signature). `macos/package.sh` **calls it** (or takes an existing app with `--app`) and then:

1. completes `Info.plist`: `dowze-note://` scheme (`CFBundleURLTypes`), exported type `ch.dowzenote.ntb`,
   category, version;
2. re-signs (hardened runtime + `macos/DowzeNote.entitlements` when the identity is real);
3. passes the app to `vpk pack`, which adds `UpdateMac` and `sq.version` (essential for updates)
   and produces the feed;
4. builds the DMG **from the app output by vpk** (not from the one from `bundle-macos.sh`),
   otherwise an app installed from the DMG could not update itself.

If `bundle-macos.sh` ever gains the URL scheme, step 1 remains idempotent (it replaces the keys).

## What has been tried

* macOS: `macos/package.sh --app dist/DowzeNote.app` on this machine (ad hoc, without notarization):
  `Info.plist` validated, vpk 1.2.161 → `osx` feed, DMG verified (`hdiutil verify`), app from the DMG
  with `UpdateMac` and valid signature (`codesign --verify --deep --strict`).
* Real Velopack cycle (small test binary): installed 1.0.0 → checks the local feed →
  downloads 1.0.1 → applies and restarts → 1.0.1; `osx-beta` channel (1.1.0-beta.1) found and
  applied on next launch.
* Windows, Linux, Flatpak: **not run** (no machine; `vpk [linux]` requires `mksquashfs`,
  `pwsh` absent). Syntax checked (`bash -n`, `xmllint`, YAML loaded) only.
