#!/bin/sh
# usage: build-web.sh [--screensaver]
set -eu
mode='<html'
if [ "${1:-}" = --screensaver ]; then mode='<html data-screensaver'; fi
cargo build --locked --release --target wasm32-unknown-unknown
mkdir -p dist
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/lull.wasm" dist/lull.wasm
sed "s/<html/$mode/" web/index.html > dist/index.html
cp web/mq_js_bundle.js dist/mq_js_bundle.js
