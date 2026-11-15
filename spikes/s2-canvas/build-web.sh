#!/bin/sh
# Construit la version web dans web/ (servir ensuite : cd web && python3 -m http.server 8091).
set -e
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/Desktop/Notability-Rust/engine/target-ink}"
cargo build --lib --target wasm32-unknown-unknown --profile wasm-release
wasm-bindgen --target web --no-typescript --out-dir web/pkg "$CARGO_TARGET_DIR/wasm32-unknown-unknown/wasm-release/s2_canvas.wasm"
ls -l web/pkg/s2_canvas_bg.wasm
gzip -9 -c web/pkg/s2_canvas_bg.wasm | wc -c | awk '{printf "gzip -9 : %.0f Ko\n", $1/1024}'
