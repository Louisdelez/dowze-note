#!/usr/bin/env bash
# Vérification croisée (cargo clippy) de dowze-note-sys pour Windows et Linux depuis macOS.
#
# `ring` (TLS de `ureq`, tiré par `velopack`) compile du C dans son script de build ; sans
# chaîne C croisée, on lui donne un compilateur et un archiveur factices qui produisent des
# fichiers vides : suffisant pour `cargo check` / `clippy` (pas d'édition de liens). Ne
# JAMAIS utiliser ces bouchons pour produire un binaire.
#   scripts/cross-check.sh            # clippy -D warnings, macOS + Windows + Linux
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HERE/../../../../engine/target-sys}"
STUBS="$CARGO_TARGET_DIR/cross-stubs"
mkdir -p "$STUBS"
cat > "$STUBS/fake-cc" <<'SH'
#!/bin/sh
# Compilateur factice : crée la sortie (-o fichier ou -Fo fichier) vide.
out=""; prev=""
for a in "$@"; do
  case "$prev" in -o) out="$a";; esac
  case "$a" in -Fo*) out="${a#-Fo}";; /Fo*) out="${a#/Fo}";; esac
  prev="$a"
done
[ -n "$out" ] && : > "$out"
exit 0
SH
cat > "$STUBS/fake-ar" <<'SH'
#!/bin/sh
# Archiveur factice : crée l'archive (.a / .lib) vide.
for a in "$@"; do
  case "$a" in -out:*|-OUT:*|/out:*|/OUT:*) : > "${a#*:}";; -*) ;; *.a|*.lib) : > "$a";; esac
done
exit 0
SH
chmod +x "$STUBS/fake-cc" "$STUBS/fake-ar"
# cc-rs déduit la famille du compilateur de son nom : clang-cl pour MSVC, clang ailleurs.
ln -sf fake-cc "$STUBS/clang-cl"; ln -sf fake-cc "$STUBS/clang"

cd "$HERE"
if [ "${1:-}" != "--cross-only" ]; then
  echo "== macOS (hôte)"
  cargo clippy --all-targets -- -D warnings
fi
for T in x86_64-pc-windows-msvc x86_64-unknown-linux-gnu; do
  echo "== $T"
  V="$(echo "$T" | tr '-' '_')"
  case "$T" in *msvc) CC="$STUBS/clang-cl";; *) CC="$STUBS/clang";; esac
  env "CC_$V=$CC" "AR_$V=$STUBS/fake-ar" \
    cargo clippy --target "$T" --lib --examples --tests -- -D warnings
done
