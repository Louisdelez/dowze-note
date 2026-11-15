#!/usr/bin/env bash
# Paquets macOS d'Encre : Encre.app signée → paquet Velopack (mises à jour) → DMG signé et
# notarisé.
#
#   packaging/macos/package.sh [--app CHEMIN/Encre.app] [--out DOSSIER]
#
# Étapes :
#   1. sans --app : cargo build --release (ENCRE_UNIVERSAL=1 : arm64 + x86_64 réunis par lipo),
#      puis scripts/bundle-macos.sh (binaire, pdfium, icône, Info.plist, signature ad hoc) ;
#   2. Info.plist complété : schéma encre://, type exporté ch.encre.ntb, catégorie ;
#   3. signature (runtime durci + packaging/macos/Encre.entitlements) ;
#   4. vpk pack (Velopack) : ajoute UpdateMac + sq.version dans le paquet, produit
#      releases.<canal>.json, *-full.nupkg (+ delta), *-Portable.zip, *-Setup.pkg ;
#   5. DMG (glisser dans Applications) construit à partir de l'app **produite par vpk**
#      (sinon l'app installée depuis le DMG ne saurait pas se mettre à jour), signé, notarisé,
#      agrafé.
#
# Variables (aucune valeur secrète dans le dépôt) :
#   ENCRE_CHANNEL                 stable (défaut) | beta  → canal Velopack osx | osx-beta
#   ENCRE_MACOS_SIGN_IDENTITY     « Developer ID Application: … » ; défaut « - » (ad hoc, local)
#   ENCRE_MACOS_INSTALLER_IDENTITY « Developer ID Installer: … » (signe le .pkg de vpk)
#   ENCRE_NOTARY_PROFILE          profil `xcrun notarytool store-credentials` ; sans lui, pas
#                                 de notarisation
#   ENCRE_UNIVERSAL=1             binaire universel (cibles aarch64 et x86_64 installées)
#   VPK                           chemin de vpk (défaut : `vpk` du PATH ; `dotnet tool install -g vpk`)
#   ENCRE_SKIP_VPK=1              DMG seul, sans Velopack
set -euo pipefail
HERE="$(cd "$(dirname "$0")/../.." && pwd)"          # apps/encre-desktop
ROOT="$(cd "$HERE/../.." && pwd)"
APP_IN=""; OUT="$ROOT/dist/macos"
while [ $# -gt 0 ]; do
  case "$1" in
    --app) APP_IN="$2"; shift 2;;
    --out) OUT="$2"; shift 2;;
    *) echo "argument inconnu : $1" >&2; exit 2;;
  esac
done
CHANNEL="${ENCRE_CHANNEL:-stable}"
case "$CHANNEL" in stable) VCHAN=osx;; beta) VCHAN=osx-beta;; *) echo "canal inconnu : $CHANNEL" >&2; exit 2;; esac
IDENTITY="${ENCRE_MACOS_SIGN_IDENTITY:--}"
VPK="${VPK:-vpk}"
VERSION="$(sed -n 's/^version *= *"\(.*\)"/\1/p' "$HERE/Cargo.toml" | head -1)"
BUNDLE_ID="ch.encre.desktop"
mkdir -p "$OUT"
WORK="$OUT/work"; rm -rf "$WORK"; mkdir -p "$WORK"

# 1. Application
if [ -z "$APP_IN" ]; then
  if [ "${ENCRE_UNIVERSAL:-0}" = 1 ]; then
    ( cd "$HERE" && cargo build --release --target aarch64-apple-darwin --target-dir "$HERE/target" \
                 && cargo build --release --target x86_64-apple-darwin --target-dir "$HERE/target" )
    mkdir -p "$HERE/target/release"
    lipo -create -output "$HERE/target/release/encre" \
      "$HERE/target/aarch64-apple-darwin/release/encre" "$HERE/target/x86_64-apple-darwin/release/encre"
  else
    ( cd "$HERE" && cargo build --release --target-dir "$HERE/target" )
  fi
  bash "$HERE/scripts/bundle-macos.sh" "$WORK"
  if [ "${ENCRE_UNIVERSAL:-0}" = 1 ]; then
    P="$ROOT/engine/crates/nb-pdf/vendor/pdfium"
    for a in mac-x64 mac-arm64; do [ -f "$P/$a/lib/libpdfium.dylib" ] || bash "$ROOT/engine/crates/nb-pdf/scripts/fetch-pdfium.sh" "$a"; done
    lipo -create -output "$WORK/Encre.app/Contents/Frameworks/libpdfium.dylib" \
      "$P/mac-x64/lib/libpdfium.dylib" "$P/mac-arm64/lib/libpdfium.dylib"
  fi
else
  ditto "$APP_IN" "$WORK/Encre.app"
fi
APP="$WORK/Encre.app"
PL="$APP/Contents/Info.plist"

# 2. Info.plist : ce que bundle-macos.sh ne déclare pas (schéma d'URL, type .ntb exporté).
PB=/usr/libexec/PlistBuddy
$PB -c "Delete :CFBundleURLTypes" "$PL" 2>/dev/null || true
$PB -c "Add :CFBundleURLTypes array" \
    -c "Add :CFBundleURLTypes:0 dict" \
    -c "Add :CFBundleURLTypes:0:CFBundleURLName string $BUNDLE_ID.url" \
    -c "Add :CFBundleURLTypes:0:CFBundleURLSchemes array" \
    -c "Add :CFBundleURLTypes:0:CFBundleURLSchemes:0 string encre" "$PL"
$PB -c "Delete :UTExportedTypeDeclarations" "$PL" 2>/dev/null || true
$PB -c "Add :UTExportedTypeDeclarations array" \
    -c "Add :UTExportedTypeDeclarations:0 dict" \
    -c "Add :UTExportedTypeDeclarations:0:UTTypeIdentifier string ch.encre.ntb" \
    -c "Add :UTExportedTypeDeclarations:0:UTTypeDescription string Note Encre" \
    -c "Add :UTExportedTypeDeclarations:0:UTTypeConformsTo array" \
    -c "Add :UTExportedTypeDeclarations:0:UTTypeConformsTo:0 string public.data" \
    -c "Add :UTExportedTypeDeclarations:0:UTTypeConformsTo:1 string public.content" \
    -c "Add :UTExportedTypeDeclarations:0:UTTypeTagSpecification dict" \
    -c "Add :UTExportedTypeDeclarations:0:UTTypeTagSpecification:public.filename-extension array" \
    -c "Add :UTExportedTypeDeclarations:0:UTTypeTagSpecification:public.filename-extension:0 string ntb" "$PL"
$PB -c "Set :LSApplicationCategoryType public.app-category.productivity" "$PL" 2>/dev/null \
  || $PB -c "Add :LSApplicationCategoryType string public.app-category.productivity" "$PL"
$PB -c "Set :CFBundleShortVersionString $VERSION" -c "Set :CFBundleVersion $VERSION" "$PL"
plutil -lint "$PL"

# 3. Signature : bibliothèques d'abord, puis l'app (runtime durci si identité réelle).
ENT="$HERE/packaging/macos/Encre.entitlements"
sign() {
  if [ "$IDENTITY" = "-" ]; then codesign --force --sign - "$@"
  else codesign --force --timestamp --options runtime --entitlements "$ENT" --sign "$IDENTITY" "$@"; fi
}
find "$APP/Contents/Frameworks" -name '*.dylib' -print0 2>/dev/null | while IFS= read -r -d '' f; do
  if [ "$IDENTITY" = "-" ]; then codesign --force --sign - "$f"; else codesign --force --timestamp --options runtime --sign "$IDENTITY" "$f"; fi
done
sign "$APP"
codesign --verify --strict --verbose=1 "$APP"

# 4. Velopack
RELEASES="$OUT/releases"; mkdir -p "$RELEASES"
DMG_SRC="$APP"
if [ "${ENCRE_SKIP_VPK:-0}" != 1 ]; then
  ARGS=(pack --packId Encre --packVersion "$VERSION" --packDir "$APP" --mainExe encre
        --packTitle Encre --packAuthors Encre --bundleId "$BUNDLE_ID" --channel "$VCHAN"
        --outputDir "$RELEASES" --signEntitlements "$ENT" --skip-updates)
  # vpk signe lui-même (deep) quand une identité est donnée ; sinon le paquet reste ad hoc.
  [ "$IDENTITY" != "-" ] && ARGS+=(--signAppIdentity "$IDENTITY")
  [ -n "${ENCRE_MACOS_INSTALLER_IDENTITY:-}" ] && ARGS+=(--signInstallIdentity "$ENCRE_MACOS_INSTALLER_IDENTITY")
  [ -n "${ENCRE_NOTARY_PROFILE:-}" ] && ARGS+=(--notaryProfile "$ENCRE_NOTARY_PROFILE")
  "$VPK" "${ARGS[@]}"
  # L'app du DMG est celle du paquet portable (UpdateMac, sq.version, signature de vpk).
  rm -rf "$WORK/portable"; mkdir -p "$WORK/portable"
  ditto -x -k "$RELEASES/Encre-$VCHAN-Portable.zip" "$WORK/portable"
  DMG_SRC="$(find "$WORK/portable" -maxdepth 1 -name '*.app' | head -1)"
  [ -f "$DMG_SRC/Contents/MacOS/UpdateMac" ] || { echo "UpdateMac absent du paquet Velopack" >&2; exit 1; }
  # Sans identité, vpk ne signe pas : UpdateMac et sq.version ajoutés cassent le sceau ad hoc.
  [ "$IDENTITY" = "-" ] && codesign --force --deep --sign - "$DMG_SRC"
  codesign --verify --deep --strict "$DMG_SRC"
fi

# 5. DMG
SUFFIX=""; [ "$CHANNEL" = beta ] && SUFFIX="-beta"
DMG="$OUT/Encre-$VERSION$SUFFIX.dmg"
STAGE="$WORK/dmg"; rm -rf "$STAGE"; mkdir -p "$STAGE"
ditto "$DMG_SRC" "$STAGE/Encre.app"
ln -s /Applications "$STAGE/Applications"
rm -f "$DMG"
hdiutil create -volname "Encre $VERSION" -srcfolder "$STAGE" -fs HFS+ -format UDZO -ov "$DMG" >/dev/null
if [ "$IDENTITY" != "-" ]; then
  codesign --force --timestamp --sign "$IDENTITY" "$DMG"
  if [ -n "${ENCRE_NOTARY_PROFILE:-}" ]; then
    xcrun notarytool submit "$DMG" --keychain-profile "$ENCRE_NOTARY_PROFILE" --wait
    xcrun stapler staple "$DMG"
  fi
fi
hdiutil verify "$DMG" >/dev/null
echo "→ $DMG"
[ -d "$RELEASES" ] && echo "→ flux Velopack ($VCHAN) : $RELEASES" && ls "$RELEASES"
