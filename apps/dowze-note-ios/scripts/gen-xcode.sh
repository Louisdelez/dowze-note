#!/bin/sh
# Dowze Note iOS — projet Xcode (optionnel) : dérive resources/xcode/Info.plist du modèle
# resources/Info.plist (variables Xcode à la place des jetons) puis génère DowzeNote.xcodeproj avec
# XcodeGen (`brew install xcodegen`). Le projet n'a aucune source Swift / Objective-C : une phase
# de script (scripts/xcode-cargo.sh) construit l'exécutable Rust et le pose dans le paquet avant
# la signature d'Xcode.
#
#   scripts/gen-xcode.sh            # Info.plist + DowzeNote.xcodeproj
#   open DowzeNote.xcodeproj            # choisir l'équipe (Signing & Capabilities), ▶︎
#   xcodebuild -project DowzeNote.xcodeproj -scheme Dowze Note -destination 'platform=iOS Simulator,name=iPad Pro 13-inch (M4)' build
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
mkdir -p resources/xcode
sed -e 's/__BUNDLE_ID__/$(PRODUCT_BUNDLE_IDENTIFIER)/g' -e 's/__VERSION__/$(MARKETING_VERSION)/' \
    -e 's/__BUILD__/$(CURRENT_PROJECT_VERSION)/' -e 's/__MIN_OS__/$(IPHONEOS_DEPLOYMENT_TARGET)/' resources/Info.plist |
  python3 -c '
import re, sys
s = sys.stdin.read()
s = re.sub(r"\t<key>CFBundleSupportedPlatforms</key>\n\t<array>\n\t\t<string>__PLATFORM__</string>\n\t</array>\n", "", s)
s = re.sub(r"<!--.*?-->", "<!-- Dérivé de resources/Info.plist par scripts/gen-xcode.sh ; ne pas modifier à la main. -->", s, count=1, flags=re.S)
sys.stdout.write(s)' > resources/xcode/Info.plist
plutil -lint resources/xcode/Info.plist
if command -v xcodegen >/dev/null 2>&1; then
  xcodegen generate --spec project.yml
else
  echo "XcodeGen absent : brew install xcodegen, puis relancer ce script." >&2
  exit 1
fi
