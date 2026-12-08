#!/bin/zsh
# Builds the builder for the browser into site/builder/pkg (needs the wasm32 target and
# wasm-bindgen-cli 0.2.130; wasm-opt, if present, makes it smaller).
set -e
cd "$(dirname "$0")/../.."
CARGO_INCREMENTAL=0 cargo build -p benthic-web --target wasm32-unknown-unknown --profile web
rm -rf site/builder/pkg
wasm-bindgen --target web --no-typescript --out-dir site/builder/pkg --out-name benthic \
  target/wasm32-unknown-unknown/web/benthic_web.wasm
if command -v wasm-opt >/dev/null; then
  wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int \
    site/builder/pkg/benthic_bg.wasm -o site/builder/pkg/benthic_bg.wasm
fi
ls -la site/builder/pkg
