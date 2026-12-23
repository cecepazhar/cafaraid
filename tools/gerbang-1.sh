#!/usr/bin/env bash
# Gate 1: every vector, 1,000,000 random cases, 200,000 families against the Python engine.
# Independent parts run side by side; evidence goes to docs/bukti/fase-1.
set -uo pipefail
cd "$(dirname "$0")/.."
# A target folder of its own: a shared one makes this wait for unrelated builds.
export CARGO_TARGET_DIR="${FARAID_TARGET:-target/faraid}" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
BUKTI="${BUKTI:-docs/bukti/fase-1}"; mkdir -p "$BUKTI"
F="--features aturan-draf"
PY="$(command -v python3 || command -v python)"
$PY -c '' 2>/dev/null || PY=python
gagal=0
catat() { local nama=$1; shift; { echo "\$ $*"; "$@" 2>&1; echo "exit $?"; } > "$BUKTI/$nama.txt"; }

catat clippy cargo clippy -p faraid-core --all-targets $F -- -D warnings
catat clippy-produksi cargo clippy -p faraid-core --all-targets -- -D warnings
catat tes-produksi cargo test --release -p faraid-core
# After the production tests: those rebuild the example without the draft rules.
cargo test --release -p faraid-core $F --no-run
cargo build --release -p faraid-core $F --example kasus_acak
cp "$CARGO_TARGET_DIR"/release/examples/kasus_acak* "$CARGO_TARGET_DIR"/ 2>/dev/null
catat tes-vektor cargo test --release -p faraid-core $F --lib --test vektor --test aturan -- --nocapture
FARAID_ACAK="${FARAID_ACAK:-1000000}" catat properti cargo test --release -p faraid-core $F --test properti -- --nocapture &
catat pertanyaan cargo test --release -p faraid-core $F --test pertanyaan -- --nocapture &
wait
N="${FARAID_BANDING:-200000}"; S=$((N / 4))
for i in 0 1 2 3; do
  catat "pembanding-$i" bash -c "set -o pipefail; '$CARGO_TARGET_DIR'/kasus_acak $((i * S)) $S | '$PY' tools/pembanding/bandingkan.py" &
done
wait
for f in "$BUKTI"/*.txt; do
  tail -n 1 "$f" | grep -q '^exit 0$' || { echo "GAGAL $f"; gagal=1; }
done
[ $gagal = 0 ] && echo "GERBANG 1 LULUS"
exit $gagal
