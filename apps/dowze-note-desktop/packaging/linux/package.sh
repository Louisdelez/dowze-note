#!/usr/bin/env bash
# Paquets Linux de Dowze Note : AppImage, .deb, Velopack (AppImage qui se met à jour) ; le manifeste
# Flatpak (Flathub) est dans flatpak/.
#
#   packaging/linux/package.sh [--bin CHEMIN/dowze-note] [--out DOSSIER] [appimage] [deb] [velopack]
#   (sans cible : les trois)
#
# Prérequis : Rust ; appimagetool (AppImage) ; dpkg-deb (.deb) ; vpk (Velopack, `dotnet tool
# install -g vpk`) ; pdfium récupéré par engine/crates/nb-pdf/scripts/fetch-pdfium.sh.
# Dépendances d'exécution : libc, libasound2 / PulseAudio-PipeWire (cpal), libxkbcommon,
# libwayland-client ou libX11 (winit, chargées dynamiquement), Vulkan/GL (wgpu).
#
# Variables :
#   DOWZE_NOTE_CHANNEL   stable (défaut) | beta → canal Velopack linux | linux-beta
#   DOWZE_NOTE_ARCH      x86_64 (défaut) | aarch64
#   APPIMAGETOOL    chemin d'appimagetool (défaut : du PATH)
#   VPK             chemin de vpk (défaut : du PATH)
#   DOWZE_NOTE_GPG_KEY   clé de signature de l'AppImage (appimagetool --sign), facultative
set -euo pipefail
HERE="$(cd "$(dirname "$0")/../.." && pwd)"          # apps/dowze-note-desktop
ROOT="$(cd "$HERE/../.." && pwd)"
PKG="$HERE/packaging/linux"
BIN=""; OUT="$ROOT/dist/linux"; TARGETS=()
while [ $# -gt 0 ]; do
  case "$1" in
    --bin) BIN="$2"; shift 2;;
    --out) OUT="$2"; shift 2;;
    appimage|deb|velopack) TARGETS+=("$1"); shift;;
    *) echo "argument inconnu : $1" >&2; exit 2;;
  esac
done
[ ${#TARGETS[@]} -eq 0 ] && TARGETS=(appimage deb velopack)
ARCH="${DOWZE_NOTE_ARCH:-x86_64}"
case "$ARCH" in x86_64) DEBARCH=amd64; PDFIUM=linux-x64; RID=linux-x64;; aarch64) DEBARCH=arm64; PDFIUM=linux-arm64; RID=linux-arm64;; *) exit 2;; esac
CHANNEL="${DOWZE_NOTE_CHANNEL:-stable}"
case "$CHANNEL" in stable) VCHAN=linux;; beta) VCHAN=linux-beta;; *) echo "canal inconnu" >&2; exit 2;; esac
VERSION="$(sed -n 's/^version *= *"\(.*\)"/\1/p' "$HERE/Cargo.toml" | head -1)"
APP_ID=ch.dowzenote.desktop
mkdir -p "$OUT"

if [ -z "$BIN" ]; then
  ( cd "$HERE" && cargo build --release --target "$ARCH-unknown-linux-gnu" --target-dir "$HERE/target" )
  BIN="$HERE/target/$ARCH-unknown-linux-gnu/release/dowze-note"
fi
PDFIUM_SO="$ROOT/engine/crates/nb-pdf/vendor/pdfium/$PDFIUM/lib/libpdfium.so"
[ -f "$PDFIUM_SO" ] || bash "$ROOT/engine/crates/nb-pdf/scripts/fetch-pdfium.sh" "$PDFIUM"

# Arborescence commune (préfixe /usr) : binaire, pdfium (lib/ à côté de bin/, cf. README),
# .desktop, MIME, métadonnées AppStream, icônes.
stage_usr() {  # $1 = racine
  local R="$1"
  install -Dm755 "$BIN" "$R/usr/bin/dowze-note"
  install -Dm644 "$PDFIUM_SO" "$R/usr/lib/libpdfium.so"
  install -Dm644 "$PKG/$APP_ID.desktop" "$R/usr/share/applications/$APP_ID.desktop"
  install -Dm644 "$PKG/$APP_ID.mime.xml" "$R/usr/share/mime/packages/$APP_ID.xml"
  sed -e "s/@VERSION@/$VERSION/" -e "s/@DATE@/$(date +%Y-%m-%d)/" "$PKG/$APP_ID.metainfo.xml" \
    | install -Dm644 /dev/stdin "$R/usr/share/metainfo/$APP_ID.metainfo.xml"
  for s in 16 32 64 128 256 512; do
    install -Dm644 "$ROOT/apps/dowze-note/icons/icon-$s.png" "$R/usr/share/icons/hicolor/${s}x${s}/apps/$APP_ID.png"
  done
}

for T in "${TARGETS[@]}"; do
  case "$T" in
  appimage)
    APPDIR="$OUT/DowzeNote.AppDir"; rm -rf "$APPDIR"; stage_usr "$APPDIR"
    cp "$PKG/$APP_ID.desktop" "$APPDIR/$APP_ID.desktop"
    cp "$ROOT/apps/dowze-note/icons/icon-256.png" "$APPDIR/$APP_ID.png"
    cat > "$APPDIR/AppRun" <<'SH'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
export PDFIUM_DYNAMIC_LIB_PATH="$HERE/usr/lib"
exec "$HERE/usr/bin/dowze-note" "$@"
SH
    chmod +x "$APPDIR/AppRun"
    SIGN=(); [ -n "${DOWZE_NOTE_GPG_KEY:-}" ] && SIGN=(--sign --sign-key "$DOWZE_NOTE_GPG_KEY")
    ARCH="$ARCH" "${APPIMAGETOOL:-appimagetool}" "${SIGN[@]}" "$APPDIR" "$OUT/DowzeNote-$VERSION-$ARCH.AppImage"
    echo "→ $OUT/DowzeNote-$VERSION-$ARCH.AppImage";;
  deb)
    DEB="$OUT/deb"; rm -rf "$DEB"; stage_usr "$DEB"
    # pdfium hors du chemin des bibliothèques système : /usr/lib/dowze-note.
    mkdir -p "$DEB/usr/lib/dowze-note"; mv "$DEB/usr/lib/libpdfium.so" "$DEB/usr/lib/dowze-note/"
    mkdir -p "$DEB/DEBIAN"
    SIZE="$(du -sk "$DEB/usr" | cut -f1)"
    cat > "$DEB/DEBIAN/control" <<CTL
Package: dowze-note
Version: $VERSION
Section: editors
Priority: optional
Architecture: $DEBARCH
Maintainer: Dowze Note <contact@invalid>
Installed-Size: $SIZE
Depends: libc6 (>= 2.31), libasound2 | libasound2t64, libxkbcommon0, libgl1 | libvulkan1
Recommends: libwayland-client0, libx11-6, libxcursor1, libxi6, libxrandr2
Description: notes manuscrites, PDF et enregistrements audio
 Dowze Note réunit écriture au stylet, texte, PDF annotés et audio synchronisé avec l'encre.
CTL
    # Lanceur : indique pdfium (le binaire cherche aussi lib/ à côté de bin/).
    mv "$DEB/usr/bin/dowze-note" "$DEB/usr/lib/dowze-note/dowze-note"
    cat > "$DEB/usr/bin/dowze-note" <<'SH'
#!/bin/sh
export PDFIUM_DYNAMIC_LIB_PATH=/usr/lib/dowze-note
exec /usr/lib/dowze-note/dowze-note "$@"
SH
    chmod 755 "$DEB/usr/bin/dowze-note"
    cat > "$DEB/DEBIAN/postinst" <<'SH'
#!/bin/sh
set -e
command -v update-mime-database >/dev/null && update-mime-database /usr/share/mime || true
command -v update-desktop-database >/dev/null && update-desktop-database -q /usr/share/applications || true
SH
    cp "$DEB/DEBIAN/postinst" "$DEB/DEBIAN/postrm"; chmod 755 "$DEB/DEBIAN/postinst" "$DEB/DEBIAN/postrm"
    dpkg-deb --root-owner-group --build "$DEB" "$OUT/dowze_note_${VERSION}_$DEBARCH.deb"
    echo "→ $OUT/dowze_note_${VERSION}_$DEBARCH.deb";;
  velopack)
    # Velopack Linux produit lui-même une AppImage qui se met à jour (flux releases.<canal>.json).
    VDIR="$OUT/velopack-stage"; rm -rf "$VDIR"; mkdir -p "$VDIR/lib"
    install -m755 "$BIN" "$VDIR/dowze-note"
    install -m644 "$PDFIUM_SO" "$VDIR/lib/libpdfium.so"
    "${VPK:-vpk}" pack --packId DowzeNote --packVersion "$VERSION" --packDir "$VDIR" --mainExe dowze-note \
      --packTitle "Dowze Note" --packAuthors "Dowze Note" --icon "$ROOT/apps/dowze-note/icons/icon-256.png" \
      --channel "$VCHAN" --runtime "$RID" --outputDir "$OUT/releases" --skip-updates
    echo "→ $OUT/releases";;
  esac
done
