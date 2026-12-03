#!/bin/sh
# Dowze Note iOS — vérifications possibles SANS Xcode (Command Line Tools seulement) :
#   1. tests de la logique sans UIKit sur l'hôte (dowze-note-ios-core) ;
#   2. cargo check + clippy -D warnings pour aarch64-apple-ios (appareil),
#      aarch64-apple-ios-sim (simulateur, Mac Apple silicon) et x86_64-apple-ios (simulateur, Mac Intel) ;
#   3. validité de l'Info.plist et des droits.
#
# Sans SDK iOS, les scripts de build C (sqlite de nb-store, psm/stacker de typst) ne trouvent pas
# d'en-têtes : on leur donne le SDK macOS (SDKROOT) — suffisant pour *vérifier* (rien n'est lié).
# whisper.cpp (cmake) est alors construit sans BLAS. Dès que Xcode est installé, le vrai SDK iOS
# est utilisé automatiquement (Accelerate compris).
#
#   scripts/check-ios.sh            # tout
#   scripts/check-ios.sh quick      # appareil seulement + tests
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$ROOT/target}
export IPHONEOS_DEPLOYMENT_TARGET=${DOWZE_NOTE_MIN_OS:-17.0}

TARGETS="aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios"
[ "${1:-}" = quick ] && TARGETS="aarch64-apple-ios"

if xcrun --sdk iphoneos --show-sdk-path >/dev/null 2>&1; then
  echo "SDK iOS présent (Xcode) : vérification avec le vrai SDK."
  unset SDKROOT || true
else
  SDKROOT=$(xcrun --sdk macosx --show-sdk-path)
  export SDKROOT
  # whisper.cpp (transcription) : avec le SDK macOS et CMAKE_SYSTEM_NAME=iOS, CMake ne trouve pas
  # Accelerate ; BLAS désactivé et pas d'optimisation « native » pour la seule vérification.
  export GGML_BLAS=${GGML_BLAS:-OFF} GGML_NATIVE=${GGML_NATIVE:-OFF}
  echo "Pas de SDK iOS : SDK macOS prêté aux scripts de build C ($SDKROOT) — vérification seulement."
fi

echo "==> Tests hôte (dowze-note-ios-core)"
(unset SDKROOT; cargo test -p dowze-note-ios-core --quiet)

for t in $TARGETS; do
  rustup target add "$t" >/dev/null 2>&1 || true
  echo "==> cargo check --target $t"
  cargo check --workspace --target "$t" --quiet
  echo "==> cargo clippy --target $t -- -D warnings"
  cargo clippy --workspace --all-targets --target "$t" --quiet -- -D warnings
done

echo "==> Info.plist et droits"
plutil -lint resources/Info.plist
plutil -lint resources/xcode/Info.plist
plutil -lint resources/PrivacyInfo.xcprivacy
plutil -lint resources/xcode/DowzeNote.entitlements
for f in scripts/*.sh; do sh -n "$f"; done
sed -e 's/__TEAM_ID__/ABCDE12345/g' -e 's/__BUNDLE_ID__/ch.dowzenote.DowzeNote/g' -e 's/__GET_TASK_ALLOW__/true/' resources/DowzeNote.entitlements | plutil -lint -
for f in resources/Assets.xcassets/Contents.json resources/Assets.xcassets/*/Contents.json; do
  python3 -m json.tool "$f" >/dev/null || { echo "JSON invalide : $f" >&2; exit 1; }
done

echo "OK : tout ce qui est vérifiable sans Xcode passe (édition de liens, signature et exécution non vérifiées)."
