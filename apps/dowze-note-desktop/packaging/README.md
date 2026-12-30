# Paquets de Dowze Note pour ordinateur

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Scripts de distribution (phase 5). Ils ne contiennent **aucune identité ni aucun secret** :
tout passe par des variables d'environnement ; sans elles, on obtient des paquets non signés
(macOS : signature ad hoc), utilisables en local.

| Plateforme | Script | Produit |
|---|---|---|
| macOS | `macos/package.sh [--app DowzeNote.app] [--out dossier]` | `Dowze Note-<v>.dmg` (signé, notarisé si identité + profil) ; flux Velopack `releases/` : `releases.osx[-beta].json`, `Dowze Note-<v>-osx-full.nupkg` (+ delta), `DowzeNote-osx-Portable.zip`, `DowzeNote-osx-Setup.pkg` |
| Windows | `windows/package.ps1 [-Arch x64\|arm64]` | Velopack : `DowzeNote-win-Setup.exe` (installation par utilisateur dans `%LocalAppData%\Dowze Note`, raccourcis Bureau + Démarrer avec AUMID), `releases.win[-beta].json`, `*.nupkg` ; `Dowze Note-<v>-<arch>.msix` (Microsoft Store) d'après `windows/AppxManifest.xml` |
| Linux | `linux/package.sh [appimage] [deb] [velopack]` | `Dowze Note-<v>-x86_64.AppImage` (appimagetool), `dowze_note_<v>_amd64.deb` (dpkg-deb), AppImage Velopack qui se met à jour + `releases.linux[-beta].json` |
| Flathub | `linux/flatpak/ch.dowzenote.desktop.yml` | manifeste `flatpak-builder` (runtime freedesktop 24.08, Rust stable, sources cargo vendues) |

Fichiers partagés Linux : `linux/ch.dowzenote.desktop.desktop` (schéma `x-scheme-handler/dowze-note`,
`.ntb`, PDF), `linux/ch.dowzenote.desktop.mime.xml` (`application/x-dowze-note-note`, `*.ntb`),
`linux/ch.dowzenote.desktop.metainfo.xml` (AppStream).

## Variables

| Variable | Rôle |
|---|---|
| `DOWZE_NOTE_CHANNEL` | `stable` (défaut) ou `beta` → canaux Velopack `osx`/`win`/`linux` ou `osx-beta`/`win-beta`/`linux-beta` (mêmes noms que `dowze_note_sys::update::Channel`) |
| `VPK` | chemin de `vpk` (Velopack CLI, `dotnet tool install -g vpk`, version alignée sur la crate `velopack`, 1.2.161) |
| `DOWZE_NOTE_MACOS_SIGN_IDENTITY` | « Developer ID Application: … » ; défaut `-` (ad hoc) |
| `DOWZE_NOTE_MACOS_INSTALLER_IDENTITY` | « Developer ID Installer: … » (le `.pkg` de vpk) |
| `DOWZE_NOTE_NOTARY_PROFILE` | profil `xcrun notarytool store-credentials` (notarisation app, pkg, DMG) |
| `DOWZE_NOTE_UNIVERSAL=1` | binaire universel arm64 + x86_64 (et pdfium réuni par `lipo`) |
| `DOWZE_NOTE_WIN_SIGN_PARAMS` | paramètres `signtool` transmis à `vpk --signParams` |
| `DOWZE_NOTE_WIN_TRUSTED_SIGN` | métadonnées Azure Trusted Signing (`vpk --azureTrustedSignFile`) |
| `DOWZE_NOTE_MSIX_PUBLISHER`, `DOWZE_NOTE_MSIX_IDENTITY` | identité du paquet Store (Partner Center) |
| `DOWZE_NOTE_MSIX_CERT`, `DOWZE_NOTE_MSIX_CERT_PASSWORD` | `.pfx` pour un MSIX chargé hors Store |
| `DOWZE_NOTE_GPG_KEY` | signature de l'AppImage |

## Rapport avec `scripts/bundle-macos.sh`

`scripts/bundle-macos.sh` (inchangé) reste l'outil de développement : il assemble `DowzeNote.app`
depuis `target/release/dowze-note` (binaire, `libpdfium.dylib` dans `Contents/Frameworks`, icône,
`Info.plist` avec types de documents et textes d'autorisation micro / audio système, signature
ad hoc). `macos/package.sh` **l'appelle** (ou prend une app existante avec `--app`) puis :

1. complète `Info.plist` : schéma `dowze-note://` (`CFBundleURLTypes`), type exporté `ch.dowzenote.ntb`,
   catégorie, version ;
2. re-signe (runtime durci + `macos/DowzeNote.entitlements` quand l'identité est réelle) ;
3. passe l'app à `vpk pack`, qui ajoute `UpdateMac` et `sq.version` (indispensables aux mises à
   jour) et produit le flux ;
4. construit le DMG **à partir de l'app sortie de vpk** (et non de celle de `bundle-macos.sh`),
   sinon une app installée depuis le DMG ne pourrait pas se mettre à jour.

Si `bundle-macos.sh` gagne un jour le schéma d'URL, l'étape 1 reste idempotente (elle remplace
les clés).

## Ce qui a été essayé

* macOS : `macos/package.sh --app dist/DowzeNote.app` sur cette machine (ad hoc, sans notarisation) :
  `Info.plist` validé, vpk 1.2.161 → flux `osx`, DMG vérifié (`hdiutil verify`), app du DMG avec
  `UpdateMac` et signature valide (`codesign --verify --deep --strict`).
* Cycle Velopack réel (petit binaire d'essai) : installé 1.0.0 → vérifie le flux local →
  télécharge 1.0.1 → applique et relance → 1.0.1 ; canal `osx-beta` (1.1.0-beta.1) trouvé et
  appliqué au lancement suivant.
* Windows, Linux, Flatpak : **non exécutés** (pas de machine ; `vpk [linux]` exige `mksquashfs`,
  `pwsh` absent). Syntaxe vérifiée (`bash -n`, `xmllint`, YAML chargé) seulement.
