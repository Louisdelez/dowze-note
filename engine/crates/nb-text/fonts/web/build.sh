#!/bin/sh
# Régénère les paquets de polices du Web (sous-ensembles HarfBuzz) à partir des polices
# complètes de `fonts/`. Outil : hb-subset (HarfBuzz ≥ 8). Les axes variables sont conservés,
# sauf `opsz` d'Inter (instancié à 14) ; la police de repli minimale est instanciée en wght 400.
set -e
cd "$(dirname "$0")"
SRC=..
# Paquet « latin » : latin de base, Latin-1, Latin étendu A/B, ponctuation, € et les quelques
# signes des étiquettes de graphes (π, −, √, ∞, ≠, ≤, ≥, flèches).
LATIN="U+0000-024F,U+2000-206F,U+20AC,U+03C0,U+2190-2193,U+2212,U+221A,U+221E,U+2260,U+2264-2265,U+FB01-FB02,U+FEFF,U+FFFD"
MONO="$LATIN,U+2190-21FF,U+2500-257F"
FALLBACK="U+0020-007E,U+00A0-00FF,U+03C0,U+2013-2014,U+2018-201D,U+2022,U+2026,U+20AC,U+2212,U+221A,U+221E,U+2260,U+2264-2265,U+FFFD"
sub() { hb-subset --no-hinting --layout-features='*' "$@"; }
INTER="--variations=opsz=14"
sub $INTER "$SRC/InterVariable.ttf"          --unicodes="$LATIN" -o Inter-Latin.ttf
sub $INTER "$SRC/InterVariable-Italic.ttf"   --unicodes="$LATIN" -o Inter-Latin-Italic.ttf
sub $INTER "$SRC/InterVariable.ttf"          --unicodes='*' --unicodes-="$LATIN" -o Inter-Extended.ttf
sub $INTER "$SRC/InterVariable-Italic.ttf"   --unicodes='*' --unicodes-="$LATIN" -o Inter-Extended-Italic.ttf
sub "$SRC/JetBrainsMono.ttf"          --unicodes="$MONO" -o JetBrainsMono-Latin.ttf
sub "$SRC/JetBrainsMono-Italic.ttf"   --unicodes="$MONO" -o JetBrainsMono-Latin-Italic.ttf
hb-subset --no-hinting --layout-features=kern --variations="wght=400 opsz=14" \
    "$SRC/InterVariable.ttf" --unicodes="$FALLBACK" -o DowzeNoteFallback.ttf
for f in *.ttf ../NotoSansArabic.ttf ../NotoSansHebrew.ttf ../LibertinusMath-Regular.otf; do
    printf '%-32s %8d o  gzip %8d o  brotli %8d o\n' "$f" "$(wc -c < "$f")" "$(gzip -9 -c "$f" | wc -c)" "$(brotli -c -q 11 "$f" | wc -c)"
done
