#!/usr/bin/env bash
# Télécharge une version figée de pdfium (binaires de bblanchon/pdfium-binaries, compilés depuis
# les sources Chromium, licence BSD-3-Clause/Apache-2.0) pour la plateforme demandée, dans
# engine/crates/nb-pdf/vendor/pdfium/<plateforme>/. À lancer par un humain ou la CI : le dépôt ne
# contient aucun binaire.
#
#   scripts/fetch-pdfium.sh mac-x64|mac-arm64|win-x64|win-arm64|linux-x64|linux-arm64|
#                           android-arm64|android-arm|android-x64|ios-device-arm64|ios-simulator-arm64
#
# Ensuite : PDFIUM_DYNAMIC_LIB_PATH=…/vendor/pdfium/<plateforme>/lib cargo test -p nb-pdf
set -euo pipefail
VERSION="${PDFIUM_VERSION:-8125}"   # doit suivre la fonction pdfium_latest de pdfium-render (0.9.5 → 8125)
PLATFORM="${1:?plateforme attendue}"
HERE="$(cd "$(dirname "$0")/.." && pwd)"
DEST="$HERE/vendor/pdfium/$PLATFORM"
URL="https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F$VERSION/pdfium-$PLATFORM.tgz"
mkdir -p "$DEST"
echo "→ $URL"
curl -fL --retry 3 -o "$DEST/pdfium.tgz" "$URL"
echo "SHA-256 (à comparer à la page de la version) :"
shasum -a 256 "$DEST/pdfium.tgz" 2>/dev/null || sha256sum "$DEST/pdfium.tgz"
tar -xzf "$DEST/pdfium.tgz" -C "$DEST"
rm "$DEST/pdfium.tgz"
ls "$DEST/lib" "$DEST/bin" 2>/dev/null || true
