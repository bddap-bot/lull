#!/bin/sh
set -eu
cargo build --locked --release --target wasm32-unknown-unknown
mkdir -p dist
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/lull.wasm" dist/lull.wasm
cp web/index.html dist/index.html
curl --fail --location --retry 3 https://raw.githubusercontent.com/not-fl3/macroquad/2c60f754b0c0e053f4c5b272fee696fb45e5aca8/js/mq_js_bundle.js -o dist/mq_js_bundle.js
