#!/usr/bin/env bash
# Gate 2: the native and WebAssembly engines answer byte for byte the same on every vector and
# 10,000 random cases, with and without draft rules, and open each other's backups.
set -uo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${FARAID_TARGET:-target/faraid}" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
BUKTI="${BUKTI:-docs/bukti/fase-2}"; mkdir -p "$BUKTI" "$CARGO_TARGET_DIR/jejak"
catat() { local nama=$1; shift; { echo "\$ $*"; "$@" 2>&1; echo "exit $?"; } > "$BUKTI/$nama.txt"; }
J="$CARGO_TARGET_DIR/jejak"
catat wasm bash tools/bangun-wasm.sh
catat clippy cargo clippy -p faraid-berkas -p faraid-wasm --all-targets -- -D warnings
catat tes-berkas cargo test --release -p faraid-berkas -p faraid-wasm
for jenis in produksi draf; do
  fitur=(); [ "$jenis" = draf ] && fitur=(--features aturan-draf)
  cargo build --release -p faraid-wasm --example jejak "${fitur[@]}" || exit 1
  mkdir -p "$J/$jenis"; cp "$CARGO_TARGET_DIR"/release/examples/jejak{,.exe} "$J/$jenis/" 2>/dev/null
done
N="${FARAID_BANDING:-10000}"; S=$((N / 2))
for jenis in produksi draf; do for i in 0 1; do
  catat "banding-$jenis-$i" bash -c "set -o pipefail; '$J/$jenis/jejak' banding $((i * S)) $S | node tools/gerbang-2/bandingkan.mjs banding $jenis" &
done; done
wait
X="$J/draf/jejak"; [ -f "$X.exe" ] && X="$X.exe"
catat cadangan node tools/gerbang-2/bandingkan.mjs cadangan "$X" "$J"
gagal=0
for f in "$BUKTI"/{wasm,clippy,tes-berkas,banding-*,cadangan}.txt; do
  tail -n 1 "$f" | grep -q '^exit 0$' || { echo "GAGAL $f"; gagal=1; }
done
[ $gagal = 0 ] && echo "GERBANG 2 LULUS"
exit $gagal
