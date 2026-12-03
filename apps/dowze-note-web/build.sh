#!/bin/sh
# Construit Dowze Note Web dans dist/ (servir ensuite : cd dist && python3 -m http.server 8093).
#   PROFILE=dev ./build.sh   → construction rapide (non optimisée)
#   OUT=… ./build.sh          → autre dossier de sortie
# Outils : cargo + cible wasm32-unknown-unknown, wasm-bindgen-cli 0.2.130 ; wasm-opt (binaryen)
# s'il est installé. Aucun outil JavaScript (ni esbuild, ni npm) : voir docs/BUILD.md.
set -e
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
PROFILE="${PROFILE:-wasm-release}"
OUT="${OUT:-$PWD/dist}"
case "$PROFILE" in dev) DIR=debug ;; *) DIR="$PROFILE" ;; esac

cargo build --lib --target wasm32-unknown-unknown --profile "$PROFILE" -p dowze-note-web
# Module d'export PDF chargé à la demande (construit à part : fonctions de nb-app distinctes).
cargo build --lib --target wasm32-unknown-unknown --profile "$PROFILE" -p dowze-note-export
# Module du Web Worker de rendu des tuiles PDF (nb-pdf seul).
cargo build --lib --target wasm32-unknown-unknown --profile "$PROFILE" -p dowze-note-pdf-worker
# Module du Web Worker d'encodage audio (session nb-audio : Opus, Ogg).
cargo build --lib --target wasm32-unknown-unknown --profile "$PROFILE" -p dowze-note-audio-worker
# Module du Web Worker de reconnaissance (rten + PP-OCRv5, Pix2Text sur option), chargé à la demande.
cargo build --lib --target wasm32-unknown-unknown --profile "$PROFILE" -p dowze-note-recognize-worker
# Module des services chargé à la demande (calendrier + fuseaux, Learn / chat).
cargo build --lib --target wasm32-unknown-unknown --profile "$PROFILE" -p dowze-note-services
mkdir -p "$OUT"
# Vide le dossier sans le supprimer (un serveur local peut y être lancé).
find "$OUT" -mindepth 1 -maxdepth 1 ! -name _test -exec rm -rf {} +
mkdir -p "$OUT/pkg"
wasm-bindgen --target web --no-typescript --out-dir "$OUT/pkg" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/$DIR/dowze_note_web.wasm"
wasm-bindgen --target web --no-typescript --out-dir "$OUT/pkg-export" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/$DIR/dowze_note_export.wasm"
wasm-bindgen --target web --no-typescript --out-dir "$OUT/pkg-pdf" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/$DIR/dowze_note_pdf_worker.wasm"
wasm-bindgen --target web --no-typescript --out-dir "$OUT/pkg-audio" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/$DIR/dowze_note_audio_worker.wasm"
wasm-bindgen --target web --no-typescript --out-dir "$OUT/pkg-recognize" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/$DIR/dowze_note_recognize_worker.wasm"
RWASM="$OUT/pkg-recognize/dowze_note_recognize_worker_bg.wasm"
wasm-bindgen --target web --no-typescript --out-dir "$OUT/pkg-services" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/$DIR/dowze_note_services.wasm"
SWASM="$OUT/pkg-services/dowze_note_services_bg.wasm"
AWASM="$OUT/pkg-audio/dowze_note_audio_worker_bg.wasm"
PWASM="$OUT/pkg-pdf/dowze_note_pdf_worker_bg.wasm"
WASM="$OUT/pkg/dowze_note_web_bg.wasm"
XWASM="$OUT/pkg-export/dowze_note_export_bg.wasm"
RAW=$(wc -c < "$WASM" | tr -d ' ')
XRAW=$(wc -c < "$XWASM" | tr -d ' ')
if [ "$PROFILE" != dev ] && command -v wasm-opt >/dev/null 2>&1; then
  for W in "$WASM" "$XWASM" "$PWASM" "$AWASM" "$RWASM" "$SWASM"; do
    wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue -o "$W.opt" "$W"
    mv "$W.opt" "$W"
  done
fi
cp -R web/. "$OUT/"
# Catalogues Fluent (nb-app `i18n-runtime` : chargés à l'exécution, aucun dans le wasm).
sh ../../engine/crates/nb-i18n/tools/export-catalogs.sh "$OUT/i18n" >/dev/null
# Polices chargées à l'exécution (nb-text sans `embedded-fonts`) : paquets de
# `nb_app::fonts::manifest()` (latin requis et précaché ; mono, extended, hebrew, arabic, math à
# la demande, mis en cache par le service worker au premier usage). CJK et émojis non livrés.
FONTS=../../engine/crates/nb-text/fonts
mkdir -p "$OUT/fonts/web"
for F in web/Inter-Latin.ttf web/Inter-Latin-Italic.ttf web/Inter-Extended.ttf web/Inter-Extended-Italic.ttf web/JetBrainsMono-Latin.ttf web/JetBrainsMono-Latin-Italic.ttf NotoSansArabic.ttf NotoSansHebrew.ttf LibertinusMath-Regular.otf; do cp "$FONTS/$F" "$OUT/fonts/$F"; done
cp "$FONTS"/*-OFL.txt "$OUT/fonts/"
# Grammaires de coloration du texte (chargées après le démarrage, hors du wasm principal).
cp patches/two-face/syntaxes-fancy-newlines.bin "$OUT/syntaxes.bin"
# Modèles de reconnaissance (facultatif) : MODELS=<dossier engine/models> les copie dans
# dist/models (sinon : réglage « Adresse des modèles » vers un CDN). Hors du précache.
if [ -n "$MODELS" ]; then
  mkdir -p "$OUT/models/ppocrv5/detection/v5-mobile" "$OUT/models/ppocrv5/languages"
  cp "$MODELS/ppocrv5/detection/v5-mobile/det.onnx" "$OUT/models/ppocrv5/detection/v5-mobile/"
  for G in latin english eslav; do mkdir -p "$OUT/models/ppocrv5/languages/$G"; cp "$MODELS/ppocrv5/languages/$G/rec.onnx" "$MODELS/ppocrv5/languages/$G/dict.txt" "$OUT/models/ppocrv5/languages/$G/"; done
  if [ -n "$MATH_MODEL" ]; then mkdir -p "$OUT/models/pix2text-mfr-1.5"; cp "$MODELS"/pix2text-mfr-1.5/*.json "$MODELS"/pix2text-mfr-1.5/*.onnx "$OUT/models/pix2text-mfr-1.5/"; fi
fi
# Version de construction : date + empreinte du wasm (cache du service worker, ?v= des ressources).
SUM=$(shasum -a 256 "$WASM" 2>/dev/null || sha256sum "$WASM")
VERSION="$(date -u +%Y%m%d%H%M)-$(echo "$SUM" | cut -c1-10)"
# Liste des fichiers précachés par le service worker (chemins relatifs).
SHELL_LIST=$(cd "$OUT" && find . -type f ! -name sw.mjs ! -name '.*' ! -name 'LICENSE*' ! -path './_test/*' ! -path './models/*' ! -path './i18n/*' ! -path './fonts/*' | sed 's|^\./||' | sort | awk 'BEGIN{printf "[\"./\""} {printf ",\"%s\"", $0} END{printf "]"}')
for f in index.html boot.mjs sw.mjs pdf-worker.mjs audio-worker.mjs recognize-worker.mjs; do
  perl -pi -e "s/__VERSION__/$VERSION/g" "$OUT/$f"
done
# Précache : fr et en (replis) et le manifeste ; la langue de l'utilisateur est mise en cache au
# premier chargement par le service worker.
SHELL_LIST=$(echo "$SHELL_LIST" | sed 's|]$|,"i18n/manifest.json","i18n/core/fr.ftl","i18n/core/en.ftl","i18n/shell/fr.ftl","i18n/shell/en.ftl","fonts/web/Inter-Latin.ttf","fonts/web/Inter-Latin-Italic.ttf"]|')
perl -pi -e "s|__SHELL__|$SHELL_LIST|" "$OUT/sw.mjs"
OPT=$(wc -c < "$WASM" | tr -d ' ')
GZ=$(gzip -9 -c "$WASM" | wc -c | tr -d ' ')
BR=$( (command -v brotli >/dev/null && brotli -c -q 9 "$WASM" | wc -c | tr -d ' ') || echo "?")
JS=$(cat "$OUT"/pkg/*.js | wc -c | tr -d ' ')
echo "Dowze Note Web $VERSION → $OUT"
FGZ=$(cat "$OUT/fonts/web/Inter-Latin.ttf" "$OUT/fonts/web/Inter-Latin-Italic.ttf" | gzip -9 | wc -c | tr -d ' ')
echo "polices : paquet latin (précaché) gzip -9 $FGZ o"
echo "wasm : brut $RAW o · après wasm-opt $OPT o · gzip -9 $GZ o · brotli $BR o · JS $JS o"
XOPT=$(wc -c < "$XWASM" | tr -d ' ')
XGZ=$(gzip -9 -c "$XWASM" | wc -c | tr -d ' ')
echo "export (à la demande) : brut $XRAW o · après wasm-opt $XOPT o · gzip -9 $XGZ o"
echo "worker PDF : brut $(wc -c < "$PWASM" | tr -d ' ') o · gzip -9 $(gzip -9 -c "$PWASM" | wc -c | tr -d ' ') o"
echo "worker audio : brut $(wc -c < "$AWASM" | tr -d ' ') o · gzip -9 $(gzip -9 -c "$AWASM" | wc -c | tr -d ' ') o"
echo "worker reconnaissance (à la demande) : brut $(wc -c < "$RWASM" | tr -d ' ') o · gzip -9 $(gzip -9 -c "$RWASM" | wc -c | tr -d ' ') o"
echo "services (à la demande) : brut $(wc -c < "$SWASM" | tr -d ' ') o · gzip -9 $(gzip -9 -c "$SWASM" | wc -c | tr -d ' ') o"
