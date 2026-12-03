#!/usr/bin/env bash
# Assemble DowzeNote.app à partir du binaire release (cargo build --release) :
# binaire, libpdfium.dylib dans Contents/Frameworks, icône .icns, Info.plist, signature ad hoc.
#   scripts/bundle-macos.sh [dossier_de_sortie]   (défaut : ../../dist)
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
OUT="${1:-$ROOT/dist}"
ARCH="$(uname -m)"; case "$ARCH" in x86_64) PDFIUM=mac-x64;; arm64) PDFIUM=mac-arm64;; esac
PDFIUM_LIB="$ROOT/engine/crates/nb-pdf/vendor/pdfium/$PDFIUM/lib/libpdfium.dylib"
[ -f "$PDFIUM_LIB" ] || bash "$ROOT/engine/crates/nb-pdf/scripts/fetch-pdfium.sh" "$PDFIUM"
VERSION="$(sed -n 's/^version *= *"\(.*\)"/\1/p' "$HERE/Cargo.toml" | head -1)"; VERSION="${VERSION:-0.1.0}"
APP="$OUT/DowzeNote.app"
rm -rf "$APP"; mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Frameworks" "$APP/Contents/Resources"
cp "$HERE/target/release/dowze-note" "$APP/Contents/MacOS/dowze-note"
strip -S "$APP/Contents/MacOS/dowze-note" 2>/dev/null || true
cp "$PDFIUM_LIB" "$APP/Contents/Frameworks/"
ICONSET="$(mktemp -d)/DowzeNote.iconset"; mkdir -p "$ICONSET"; I="$ROOT/apps/dowze-note/icons"
for s in 16 32 128 256 512; do cp "$I/icon-$s.png" "$ICONSET/icon_${s}x${s}.png"; done
cp "$I/icon-32.png" "$ICONSET/icon_16x16@2x.png"; cp "$I/icon-64.png" "$ICONSET/icon_32x32@2x.png"
cp "$I/icon-256.png" "$ICONSET/icon_128x128@2x.png"; cp "$I/icon-512.png" "$ICONSET/icon_256x256@2x.png"
cp "$I/icon-1024.png" "$ICONSET/icon_512x512@2x.png"
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/DowzeNote.icns"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Dowze Note</string>
  <key>CFBundleDisplayName</key><string>Dowze Note</string>
  <key>CFBundleIdentifier</key><string>ch.dowzenote.desktop</string>
  <key>CFBundleExecutable</key><string>dowze-note</string>
  <key>CFBundleIconFile</key><string>DowzeNote</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSMicrophoneUsageDescription</key><string>Dowze Note enregistre l'audio de vos notes.</string>
  <key>NSAudioCaptureUsageDescription</key><string>Dowze Note enregistre le son de l'ordinateur pendant vos réunions.</string>
  <key>NSScreenCaptureUsageDescription</key><string>Dowze Note utilise la capture d'écran uniquement pour enregistrer le son de l'ordinateur pendant vos réunions.</string>
  <key>CFBundleURLTypes</key><array>
    <dict><key>CFBundleURLName</key><string>ch.dowzenote.desktop</string>
      <key>CFBundleURLSchemes</key><array><string>dowze-note</string></array></dict>
  </array>
  <key>CFBundleDocumentTypes</key><array>
    <dict><key>CFBundleTypeName</key><string>Note Dowze Note (.ntb)</string><key>CFBundleTypeRole</key><string>Editor</string>
      <key>CFBundleTypeExtensions</key><array><string>ntb</string></array></dict>
    <dict><key>CFBundleTypeName</key><string>PDF</string><key>CFBundleTypeRole</key><string>Viewer</string>
      <key>LSItemContentTypes</key><array><string>com.adobe.pdf</string></array></dict>
  </array>
</dict></plist>
PLIST
codesign --force --deep --sign - "$APP" >/dev/null 2>&1 || echo "signature ad hoc impossible (l'app fonctionne quand même en local)"
du -sh "$APP"; echo "→ $APP"
