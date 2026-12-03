#!/bin/sh
# Builds the web target into dist-web/ (serve it with: python3 -m http.server 8092 -d dist-web)
set -e
cd "$(dirname "$0")"
cargo build --lib --target wasm32-unknown-unknown --profile release-small
rm -rf dist-web && mkdir dist-web
wasm-bindgen --target web --no-typescript --out-dir dist-web target/wasm32-unknown-unknown/release-small/dowze_note_s1_ui.wasm
cp web/index.html dist-web/
ls -l dist-web
