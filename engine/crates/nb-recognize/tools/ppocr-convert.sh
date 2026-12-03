#!/bin/sh
# Recette reproductible : PP-OCRv5 (poids officiels PaddlePaddle sur Hugging Face, révisions
# figées) → ONNX, contrôle numérique, empreintes. Tout se fait dans WORK (hors du dépôt).
#
#   sh tools/ppocr-convert.sh WORK [MODELS_DIR]
#
# Prérequis : uv, cmake, un compilateur C++. Sur macOS x86_64, ni paddlepaddle ≥ 3.1 ni
# paddle2onnx n'ont de roue : paddlepaddle 3.0.0 (roue x86_64) et paddle2onnx 2.1.0 compilé
# depuis ses sources (avec protobuf 21.12) ; sur arm64 / Linux, `pip install paddle2onnx==2.1.0`
# suffit.
set -eux
TOOLS="$(cd "$(dirname "$0")" && pwd)"
WORK="$1"
MODELS="${2:-$(cd "$TOOLS/../../.." && pwd)/models}"
mkdir -p "$WORK/conv/paddle" "$WORK/conv/src"
cd "$WORK/conv"
uv venv --python 3.12 venv
uv pip install --python venv/bin/python "paddlepaddle==3.0.0" onnx onnxruntime numpy pyyaml setuptools cmake setuptools-scm build wheel
if ! venv/bin/python -c "import paddle2onnx" 2>/dev/null; then
  if [ "$(uname -m)" = "arm64" ] || [ "$(uname -s)" = "Linux" ]; then
    uv pip install --python venv/bin/python "paddle2onnx==2.1.0"
  else
    cd src
    [ -d protobuf ] || git clone -q --depth 1 --branch v21.12 https://github.com/protocolbuffers/protobuf.git protobuf
    (cd protobuf && git submodule update --init --depth 1 -q && mkdir -p b && cd b &&
     cmake ../cmake -DCMAKE_INSTALL_PREFIX="$PWD/inst" -Dprotobuf_BUILD_SHARED_LIBS=OFF -DCMAKE_POSITION_INDEPENDENT_CODE=ON \
       -Dprotobuf_BUILD_TESTS=OFF -DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_STANDARD=14 >/dev/null && make -j8 >/dev/null && make install >/dev/null)
    [ -d p2o ] || git clone -q --depth 1 --branch v2.1.0 https://github.com/PaddlePaddle/Paddle2ONNX.git p2o
    (cd p2o && git submodule update --init --depth 1 -q &&
     PATH="$WORK/conv/src/protobuf/b/inst/bin:$WORK/conv/venv/bin:$PATH" \
     CXXFLAGS="-Wno-invalid-specialization" CMAKE_ARGS="-DCMAKE_CXX_FLAGS=-Wno-invalid-specialization" \
     ../../venv/bin/python -m build --wheel --no-isolation --skip-dependency-check)
    uv pip install --python ../venv/bin/python p2o/dist/paddle2onnx-2.1.0-*.whl
    cd ..
  fi
fi
# Poids officiels, révisions figées.
for spec in PP-OCRv3_mobile_det@58f4e5b132e34e516486fb0d0266c662feb48ca1 \
            PP-OCRv5_mobile_det@0d63e78e2b680928f6b1747d76a08db6e645efb7 \
            PP-OCRv5_server_det@ca867c897ecbca8873081573a802ad70d499cb94 \
            latin_PP-OCRv5_mobile_rec@ab2cd5cc5fa6309be2e5acdfe66eca2c2c127d57 \
            eslav_PP-OCRv5_mobile_rec@7553801264d3379d8d2e854971989e5e26c22e03 \
            en_PP-OCRv5_mobile_rec@267c36e24c331595590fe7bd72bde2436fd286f2 \
            PP-LCNet_x1_0_doc_ori@d3b95a6dff5fe8a94f2748e12b61cb26818a0df8; do
  m="${spec%@*}"; rev="${spec#*@}"
  mkdir -p "paddle/$m"
  for f in inference.json inference.pdiparams inference.yml; do
    [ -s "paddle/$m/$f" ] || curl -sfL -o "paddle/$m/$f" "https://huggingface.co/PaddlePaddle/$m/resolve/$rev/$f"
  done
done
# Conversion (opset 11), dictionnaires tirés de inference.yml, comparaison à l'inférence Paddle.
venv/bin/python -I "$TOOLS/ppocr-convert.py" "$WORK" "$MODELS"
cat out/report.json
# Disposition attendue par fetch-models.sh (DOWZE_NOTE_MODELS_SRC="$WORK/dowze-note-models").
D="$WORK/dowze-note-models/ppocrv5"
mkdir -p "$D/detection/v3" "$D/detection/v5" "$D/detection/v5-mobile" "$D/languages/latin" "$D/languages/eslav" "$D/languages/english" "$D/preprocessing/doc-orientation"
cp out/PP-OCRv3_mobile_det/det.onnx "$D/detection/v3/"
cp out/PP-OCRv5_server_det/det.onnx "$D/detection/v5/"
cp out/PP-OCRv5_mobile_det/det.onnx "$D/detection/v5-mobile/"
cp out/latin_PP-OCRv5_mobile_rec/rec.onnx out/latin_PP-OCRv5_mobile_rec/dict.txt "$D/languages/latin/"
cp out/eslav_PP-OCRv5_mobile_rec/rec.onnx out/eslav_PP-OCRv5_mobile_rec/dict.txt "$D/languages/eslav/"
cp out/en_PP-OCRv5_mobile_rec/rec.onnx out/en_PP-OCRv5_mobile_rec/dict.txt "$D/languages/english/"
cp out/PP-LCNet_x1_0_doc_ori/doc_ori.onnx "$D/preprocessing/doc-orientation/"
(cd "$WORK/dowze-note-models" && find ppocrv5 -type f | sort | xargs shasum -a 256)
