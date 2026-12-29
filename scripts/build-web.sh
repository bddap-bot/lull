#!/bin/sh
set -eu
cargo build --locked --release --target wasm32-unknown-unknown
rm -rf dist
mkdir dist
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/lull.wasm" web/index.html web/controls.js \
  web/mq_js_bundle.js web/manifest.webmanifest web/icon.png web/pieces dist/
git rev-parse HEAD > dist/commit
node scripts/previews.mjs
cd dist
sums=$(sha256sum -- *)
echo "$sums" > SHA256SUMS
