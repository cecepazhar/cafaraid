#!/usr/bin/env bash
# Builds crates/faraid-wasm twice: `produksi` hides unapproved rules, `draf` shows them.
# Needs wasm-bindgen 0.2.128: `cargo install wasm-bindgen-cli --version 0.2.128 --locked`.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${FARAID_TARGET:-target/faraid}" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
WB="$(command -v wasm-bindgen || echo target/alat/bin/wasm-bindgen)"
OUT=packages/faraid-ui/wasm
for jenis in ${1:-produksi draf}; do
  fitur=(); [ "$jenis" = draf ] && fitur=(--features aturan-draf)
  cargo build --release --target wasm32-unknown-unknown -p faraid-wasm "${fitur[@]}"
  "$WB" --target web --out-dir "$OUT/$jenis" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/faraid_wasm.wasm"
done
ls -la "$OUT"/*/*.wasm
