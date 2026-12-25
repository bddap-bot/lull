#!/bin/sh
set -eu
cargo build --locked --release --target wasm32-unknown-unknown
rm -rf dist
mkdir dist
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/lull.wasm" web/index.html web/mq_js_bundle.js dist/
git rev-parse HEAD > dist/commit
cd dist
sums=$(sha256sum -- *)
echo "$sums" > SHA256SUMS
