#!/bin/sh
# Phase de script du projet Xcode : construit l'exécutable Rust pour la plateforme et
# l'architecture demandées par Xcode, puis le copie dans le paquet (avant la signature).
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
unset SDKROOT || true
case "${PLATFORM_NAME:-iphoneos}" in
  iphonesimulator)
    case "${NATIVE_ARCH_ACTUAL:-$(uname -m)}" in
      arm64) TARGET=aarch64-apple-ios-sim ;;
      *) TARGET=x86_64-apple-ios ;;
    esac ;;
  *) TARGET=aarch64-apple-ios ;;
esac
PROFILE=debug
FLAG=""
if [ "${CONFIGURATION:-Debug}" = "Release" ]; then PROFILE=release; FLAG="--release"; fi
# shellcheck disable=SC2086
(cd "$ROOT" && cargo build -p dowze-note-ios --bin DowzeNote --target "$TARGET" $FLAG ${DOWZE_NOTE_FEATURES:+--features $DOWZE_NOTE_FEATURES})
mkdir -p "$TARGET_BUILD_DIR/$CONTENTS_FOLDER_PATH"
cp "$CARGO_TARGET_DIR/$TARGET/$PROFILE/DowzeNote" "$TARGET_BUILD_DIR/$EXECUTABLE_PATH"
cp "$ROOT"/resources/icons/AppIcon-*.png "$TARGET_BUILD_DIR/$CONTENTS_FOLDER_PATH/"
