#!/bin/sh
# Installe les modèles de nb-recognize dans engine/models/ (ignoré par git), vérifiés par SHA-256
# (models.sha256). Rien n'est commité.
#
#   sh fetch-models.sh [all|ppocr|mfr|ocrs|research]
#
# Provenance :
#   ppocr  — artefacts DOWZE_NOTE : ONNX convertis par nous depuis les poids officiels PaddlePaddle
#            (recette : tools/ppocr-convert.sh, README « Provenance »). Source :
#              DOWZE_NOTE_MODELS_SRC=<dossier local>   (copie ; ex. sortie de tools/ppocr-convert.sh)
#              DOWZE_NOTE_MODELS_BASE=<URL>            (hébergement du propriétaire ; défaut : URL
#                                                  provisoire non résolue, à remplacer)
#   mfr    — Pix2Text MFR 1.5 : ONNX publiés par l'auteur du modèle (breezedeus, MIT), révision
#            figée 1cef9f0 (pas de poids PyTorch publiés : pas de conversion possible de notre côté).
#   ocrs   — modèles publiés par l'auteur d'ocrs (S3) ; repli léger.
#   research — TrOCR (recherche seulement, poids IAM non commerciaux) : jamais par « all ».
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="${DOWZE_NOTE_MODELS_DIR:-$(cd "$HERE/../.." && pwd)/models}"
BASE="${DOWZE_NOTE_MODELS_BASE:-https://models.dowze-note.invalid/v1}"
HF="https://huggingface.co"
MANIFEST="$HERE/models.sha256"

sha_of() { grep "  $1\$" "$MANIFEST" | cut -d' ' -f1; }
verify() { # chemin relatif
  want="$(sha_of "$1")"
  [ -n "$want" ] || { echo "pas d'empreinte pour $1" >&2; return 1; }
  got="$(shasum -a 256 "$ROOT/$1" | cut -d' ' -f1)"
  [ "$got" = "$want" ] || { echo "EMPREINTE INCORRECTE : $1 ($got ≠ $want)" >&2; rm -f "$ROOT/$1"; return 1; }
}
fetch() { # chemin relatif, URL
  mkdir -p "$(dirname "$ROOT/$1")"
  if [ ! -s "$ROOT/$1" ]; then
    echo "→ $1"
    if ! curl -fsSL --retry 3 -o "$ROOT/$1.part" "$2"; then
      rm -f "$ROOT/$1.part"
      echo "téléchargement impossible : $2 (artefacts Dowze Note : définir DOWZE_NOTE_MODELS_BASE ou DOWZE_NOTE_MODELS_SRC)" >&2
      return 1
    fi
    mv "$ROOT/$1.part" "$ROOT/$1"
  fi
  verify "$1"
}
own() { # artefact Dowze Note : copie locale ou hébergement du propriétaire
  if [ -n "${DOWZE_NOTE_MODELS_SRC:-}" ]; then
    mkdir -p "$(dirname "$ROOT/$1")"
    [ -s "$ROOT/$1" ] || cp "$DOWZE_NOTE_MODELS_SRC/$1" "$ROOT/$1"
    verify "$1"
  else
    fetch "$1" "$BASE/$1"
  fi
}
ppocr() {
  for f in $(grep '  ppocrv5/' "$MANIFEST" | sed 's/.*  //'); do own "$f"; done
}
mfr() {
  for f in config.json generation_config.json preprocessor_config.json tokenizer.json encoder_model.onnx decoder_model.onnx; do
    fetch "pix2text-mfr-1.5/$f" "$HF/breezedeus/pix2text-mfr-1.5/resolve/1cef9f0bdcd6a4c63df7de1311fb0894593340cc/$f"
  done
}
ocrs() {
  fetch ocrs/text-detection.onnx https://ocrs-models.s3-accelerate.amazonaws.com/text-detection.onnx
  fetch ocrs/text-recognition.onnx https://ocrs-models.s3-accelerate.amazonaws.com/text-recognition.onnx
}
research() { # TrOCR : non vérifié par empreinte (banc seulement)
  for f in config.json generation_config.json preprocessor_config.json tokenizer.json onnx/encoder_model.onnx onnx/decoder_model.onnx; do
    mkdir -p "$ROOT/trocr-small-handwritten"
    out="$ROOT/trocr-small-handwritten/$(basename $f)"
    [ -s "$out" ] || curl -fL --retry 3 -o "$out" "$HF/Xenova/trocr-small-handwritten/resolve/main/$f"
  done
}
case "${1:-all}" in
  ppocr) ppocr ;;
  mfr) mfr ;;
  ocrs) ocrs ;;
  research) research ;;
  all) ppocr; mfr; ocrs ;;
  *) echo "usage : $0 [all|ppocr|mfr|ocrs|research]" >&2; exit 2 ;;
esac
