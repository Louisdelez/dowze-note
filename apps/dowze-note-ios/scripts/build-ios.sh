#!/bin/sh
# Dowze Note iOS — construction, assemblage, signature et lancement (Xcode requis).
#
#   scripts/build-ios.sh sim            # simulateur : build, .app, signature ad hoc, install, lancement
#   scripts/build-ios.sh device         # appareil : build arm64, profil, signature, install, lancement
#   scripts/build-ios.sh ipa            # archive App Store / TestFlight (DowzeNote.ipa, signée « Apple Distribution »)
#   scripts/build-ios.sh icons          # régénère les icônes PNG depuis resources/AppIcon.svg (Quick Look)
#
# Options : --release (profil release ; implicite pour « ipa »), --no-run (ne pas installer ni lancer).
#
# Variables d'environnement :
#   DOWZE_NOTE_BUNDLE_ID      identifiant du paquet (défaut : ch.dowzenote.DowzeNote)
#   DOWZE_NOTE_TEAM_ID        identifiant d'équipe Apple Developer (10 caractères) — requis pour device/ipa
#   DOWZE_NOTE_SIGN_IDENTITY  identité de signature (défaut : « Apple Development », « Apple Distribution » pour ipa)
#   DOWZE_NOTE_PROFILE        chemin d'un .mobileprovision (sinon recherche automatique par équipe + paquet)
#   DOWZE_NOTE_SIM            nom ou UDID du simulateur (défaut : premier iPad disponible)
#   DOWZE_NOTE_DEVICE         UDID de l'appareil (défaut : premier appareil connecté)
#   DOWZE_NOTE_VERSION / DOWZE_NOTE_BUILD   version affichée / numéro de build (défaut : Cargo.toml / horodatage)
#   DOWZE_NOTE_MIN_OS         version minimale d'iOS (défaut : 17.0)
#   DOWZE_NOTE_FEATURES       fonctions cargo supplémentaires (ex. « pdfium-static », avec PDFIUM_STATIC_LIB_PATH)
#   ASC_KEY_ID / ASC_ISSUER_ID   clé API App Store Connect : « ipa » téléverse alors vers TestFlight
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
MODE=${1:-sim}
shift || true
PROFILE_DIR=debug
CARGO_PROFILE=""
RUN=1
for a in "$@"; do
  case "$a" in
    --release) PROFILE_DIR=release; CARGO_PROFILE="--release" ;;
    --no-run) RUN=0 ;;
    *) echo "option inconnue : $a" >&2; exit 2 ;;
  esac
done
[ "$MODE" = ipa ] && { PROFILE_DIR=release; CARGO_PROFILE="--release"; RUN=0; }

BUNDLE_ID=${DOWZE_NOTE_BUNDLE_ID:-ch.dowzenote.DowzeNote}
MIN_OS=${DOWZE_NOTE_MIN_OS:-17.0}
VERSION=${DOWZE_NOTE_VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)}
BUILD=${DOWZE_NOTE_BUILD:-$(date +%Y%m%d%H%M)}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$ROOT/target}
export IPHONEOS_DEPLOYMENT_TARGET=$MIN_OS
# Un SDKROOT macOS (laissé par check-ios.sh) casserait la compilation C pour iOS.
unset SDKROOT || true

die() { echo "erreur : $*" >&2; exit 1; }
step() { printf '\n==> %s\n' "$*"; }

render_icons() {
  step "Icônes depuis resources/AppIcon.svg"
  tmp=$(mktemp -d)
  qlmanage -t -s 1024 -o "$tmp" "$ROOT/resources/AppIcon.svg" >/dev/null 2>&1 || die "qlmanage a échoué"
  src="$tmp/AppIcon.svg.png"
  # Sans transparence (exigence App Store) : PNG → JPEG → PNG avec sips.
  sips -s format jpeg "$src" --out "$tmp/flat.jpg" >/dev/null
  sips -s format png "$tmp/flat.jpg" --out "$ROOT/resources/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" >/dev/null
  for s in 120 152 167 180; do
    sips -z $s $s "$ROOT/resources/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" --out "$ROOT/resources/icons/AppIcon-$s.png" >/dev/null
  done
  rm -rf "$tmp"
  echo "icônes écrites dans resources/"
}

if [ "$MODE" = icons ]; then render_icons; exit 0; fi

xcrun --sdk iphoneos --show-sdk-path >/dev/null 2>&1 || die "SDK iOS introuvable : installez Xcode puis « sudo xcode-select -s /Applications/Xcode.app/Contents/Developer »"

case "$MODE" in
  sim)
    case "$(uname -m)" in
      arm64) TARGET=aarch64-apple-ios-sim ;;
      *) TARGET=x86_64-apple-ios ;;
    esac
    PLATFORM=iPhoneSimulator; SDK=iphonesimulator ;;
  device|ipa) TARGET=aarch64-apple-ios; PLATFORM=iPhoneOS; SDK=iphoneos ;;
  *) die "mode inconnu : $MODE (sim | device | ipa | icons)" ;;
esac

step "Cible Rust $TARGET"
rustup target add "$TARGET" >/dev/null
FEATURES=""
[ -n "${DOWZE_NOTE_FEATURES:-}" ] && FEATURES="--features $DOWZE_NOTE_FEATURES"
# shellcheck disable=SC2086
(cd "$ROOT" && cargo build -p dowze-note-ios --bin DowzeNote --target "$TARGET" $CARGO_PROFILE $FEATURES)
BIN="$CARGO_TARGET_DIR/$TARGET/$PROFILE_DIR/DowzeNote"
[ -f "$BIN" ] || die "exécutable absent : $BIN"

OUT="$ROOT/build/$MODE"
APP="$OUT/DowzeNote.app"
step "Assemblage de $APP"
rm -rf "$APP"
mkdir -p "$APP"
cp "$BIN" "$APP/DowzeNote"
printf 'APPL????' > "$APP/PkgInfo"
sed -e "s/__BUNDLE_ID__/$BUNDLE_ID/g" -e "s/__VERSION__/$VERSION/g" -e "s/__BUILD__/$BUILD/g" \
    -e "s/__MIN_OS__/$MIN_OS/g" -e "s/__PLATFORM__/$PLATFORM/g" "$ROOT/resources/Info.plist" > "$APP/Info.plist"
/usr/libexec/PlistBuddy -c "Add :DTPlatformName string $SDK" "$APP/Info.plist" >/dev/null
/usr/libexec/PlistBuddy -c "Add :DTSDKName string $SDK$(xcrun --sdk $SDK --show-sdk-version)" "$APP/Info.plist" >/dev/null
/usr/libexec/PlistBuddy -c "Add :DTPlatformVersion string $(xcrun --sdk $SDK --show-sdk-version)" "$APP/Info.plist" >/dev/null
/usr/libexec/PlistBuddy -c "Add :DTXcode string $(xcodebuild -version | sed -n 's/Xcode \([0-9]*\)\.\([0-9]*\).*/\1\20/p' | head -1)" "$APP/Info.plist" >/dev/null 2>&1 || true

step "Catalogue d'assets (actool)"
if xcrun -f actool >/dev/null 2>&1 && xcrun actool --version >/dev/null 2>&1; then
  PARTIAL="$OUT/assets-partial.plist"
  xcrun actool "$ROOT/resources/Assets.xcassets" --compile "$APP" --platform "$SDK" \
    --minimum-deployment-target "$MIN_OS" --app-icon AppIcon --accent-color AccentColor \
    --target-device iphone --target-device ipad --output-partial-info-plist "$PARTIAL" \
    --output-format human-readable-text --notices --warnings >/dev/null
  /usr/libexec/PlistBuddy -c "Merge $PARTIAL" "$APP/Info.plist" >/dev/null || true
else
  echo "actool indisponible : icônes PNG de repli (pas de couleur d'écran de lancement)"
fi
cp "$ROOT"/resources/icons/AppIcon-*.png "$APP/"
# Manifeste de confidentialité (App Store) à la racine du paquet.
cp "$ROOT/resources/PrivacyInfo.xcprivacy" "$APP/PrivacyInfo.xcprivacy"
plutil -convert binary1 "$APP/Info.plist"

# ---------------------------------------------------------------- signature
sign_device() {
  TEAM=${DOWZE_NOTE_TEAM_ID:-}
  [ -n "$TEAM" ] || die "DOWZE_NOTE_TEAM_ID requis (identifiant d'équipe, developer.apple.com › Membership)"
  PROFILE=${DOWZE_NOTE_PROFILE:-}
  if [ -z "$PROFILE" ]; then
    for d in "$HOME/Library/Developer/Xcode/UserData/Provisioning Profiles" "$HOME/Library/MobileDevice/Provisioning Profiles"; do
      [ -d "$d" ] || continue
      for p in "$d"/*.mobileprovision; do
        [ -f "$p" ] || continue
        info=$(security cms -D -i "$p" 2>/dev/null) || continue
        appid=$(printf '%s' "$info" | plutil -extract Entitlements.application-identifier raw -o - - 2>/dev/null || true)
        case "$appid" in
          "$TEAM.$BUNDLE_ID"|"$TEAM.*")
            if [ "$1" = dist ]; then
              printf '%s' "$info" | plutil -extract Entitlements.get-task-allow raw -o - - 2>/dev/null | grep -q false || continue
            fi
            PROFILE="$p"; break 2 ;;
        esac
      done
    done
  fi
  [ -n "$PROFILE" ] || die "aucun profil de provisionnement pour $TEAM.$BUNDLE_ID (voir README, § Provisionnement)"
  echo "profil : $PROFILE"
  cp "$PROFILE" "$APP/embedded.mobileprovision"
  ENT="$OUT/DowzeNote.entitlements"
  GTA=true
  [ "$1" = dist ] && GTA=false
  sed -e "s/__TEAM_ID__/$TEAM/g" -e "s/__BUNDLE_ID__/$BUNDLE_ID/g" -e "s/__GET_TASK_ALLOW__/$GTA/" "$ROOT/resources/DowzeNote.entitlements" > "$ENT"
  if [ "$1" = dist ]; then
    /usr/libexec/PlistBuddy -c "Add :beta-reports-active bool true" "$ENT" >/dev/null
    IDENTITY=${DOWZE_NOTE_SIGN_IDENTITY:-Apple Distribution}
  else
    IDENTITY=${DOWZE_NOTE_SIGN_IDENTITY:-Apple Development}
  fi
  codesign --force --timestamp=none --sign "$IDENTITY" --entitlements "$ENT" --generate-entitlement-der "$APP"
  codesign --verify --verbose=2 "$APP"
}

case "$MODE" in
  sim)
    step "Signature ad hoc (simulateur)"
    codesign --force --sign - --timestamp=none "$APP"
    ;;
  device)
    step "Signature (développement)"
    sign_device dev
    ;;
  ipa)
    step "Signature (distribution)"
    sign_device dist
    step "Archive DowzeNote.ipa"
    rm -rf "$OUT/Payload" "$OUT/DowzeNote.ipa"
    mkdir -p "$OUT/Payload"
    cp -R "$APP" "$OUT/Payload/"
    (cd "$OUT" && zip -qry DowzeNote.ipa Payload)
    rm -rf "$OUT/Payload"
    echo "$OUT/DowzeNote.ipa"
    if [ -n "${ASC_KEY_ID:-}" ] && [ -n "${ASC_ISSUER_ID:-}" ]; then
      step "Téléversement vers App Store Connect (TestFlight)"
      xcrun altool --upload-app --type ios --file "$OUT/DowzeNote.ipa" --apiKey "$ASC_KEY_ID" --apiIssuer "$ASC_ISSUER_ID"
    else
      echo "Pour TestFlight : ASC_KEY_ID et ASC_ISSUER_ID (clé dans ~/.appstoreconnect/private_keys/), ou l'app Transporter."
    fi
    ;;
esac

[ "$RUN" = 1 ] || { echo "Prêt : $APP"; exit 0; }

# ---------------------------------------------------------------- installation et lancement
case "$MODE" in
  sim)
    SIM=${DOWZE_NOTE_SIM:-}
    if [ -z "$SIM" ]; then
      SIM=$(xcrun simctl list devices available | sed -n 's/^ *\(iPad[^(]*\) (\([0-9A-F-]*\)).*/\2/p' | head -1)
    fi
    [ -n "$SIM" ] || die "aucun simulateur iPad : Xcode › Settings › Platforms › iOS"
    step "Simulateur $SIM"
    xcrun simctl boot "$SIM" 2>/dev/null || true
    open -a Simulator
    xcrun simctl bootstatus "$SIM" -b >/dev/null
    xcrun simctl install "$SIM" "$APP"
    xcrun simctl launch --console-pty "$SIM" "$BUNDLE_ID"
    ;;
  device)
    DEV=${DOWZE_NOTE_DEVICE:-}
    if xcrun -f devicectl >/dev/null 2>&1; then
      if [ -z "$DEV" ]; then
        DEV=$(xcrun devicectl list devices 2>/dev/null | awk '/available|connected/ {for (i=1;i<=NF;i++) if ($i ~ /^[0-9A-F]{8}-/) {print $i; exit}}')
      fi
      [ -n "$DEV" ] || die "aucun appareil (branchez l'iPad, mode développeur activé) ou DOWZE_NOTE_DEVICE"
      step "Appareil $DEV (devicectl)"
      xcrun devicectl device install app --device "$DEV" "$APP"
      xcrun devicectl device process launch --console --device "$DEV" "$BUNDLE_ID"
    elif command -v ios-deploy >/dev/null 2>&1; then
      step "Appareil (ios-deploy)"
      ios-deploy ${DEV:+--id "$DEV"} --bundle "$APP" --debug
    else
      die "ni devicectl (Xcode 15+) ni ios-deploy (brew install ios-deploy)"
    fi
    ;;
esac
