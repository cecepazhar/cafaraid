#!/usr/bin/env bash
# Gate 7: AI help. Payloads, masking, answer checks, prompt injection, the three sources, the screens,
# 100 + 100 evaluation cases on the stand-in, and the real gateway when its repository is next to this one.
set -uo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
BUKTI="${BUKTI:-docs/bukti/fase-7}"; mkdir -p "$BUKTI"
catat() { local nama=$1; shift; { echo "\$ $*"; "$@" 2>&1 | grep -v LNK4099; echo "exit ${PIPESTATUS[0]}"; } > "$BUKTI/$nama.txt"; }
[ -d /c/Strawberry/perl/bin ] && export PATH="/c/Strawberry/perl/bin:$PATH"
faraid() { CARGO_TARGET_DIR=target/faraid "$@"; }
app() { CARGO_TARGET_DIR="${APP_TARGET:-target/app}" "$@"; }
GW="${GATEWAY:-../ca-ai-gateway}"
{
  catat isi-draf faraid cargo test -p faraid-ai --features aturan-draf
  catat isi faraid cargo test -p faraid-ai
  catat isi-clippy faraid cargo clippy -p faraid-ai --all-targets --features aturan-draf -- -D warnings
  catat isi-clippy-produksi faraid cargo clippy -p faraid-ai --all-targets -- -D warnings
} &
{ catat layar pnpm --dir packages/faraid-ui test; catat layar-check pnpm --dir packages/faraid-ui check; } &
{ catat frontend npm --prefix frontend run test; catat frontend-check npm --prefix frontend run check; } &
{
  catat sumber-draf app cargo test -p caf-core --features aturan-draf --test bantuan_ai_tests
  catat penilaian app cargo run -q -p caf-core --features aturan-draf --example nilai_ai -- "$BUKTI/penilaian.json"
  catat sumber app cargo test -p caf-core --test bantuan_ai_tests
  if [ -d "$GW" ]; then
    catat gateway bash tools/uji-gateway.sh
    # Both sides must use the same instructions and the same answer vectors.
    catat sama bash -c "diff --strip-trailing-cr crates/faraid-ai/tests/vektor.json $GW/internal/tugas/vektor.json && diff -r --strip-trailing-cr crates/faraid-ai/prompt $GW/internal/tugas/prompt"
  fi
} &
wait
gagal=0
for f in "$BUKTI"/{isi-draf,isi,isi-clippy,isi-clippy-produksi,layar,layar-check,frontend,frontend-check,sumber-draf,penilaian,sumber}.txt "$BUKTI"/{gateway,sama}.txt; do
  case "$f" in */gateway.txt | */sama.txt) [ -d "$GW" ] || { echo "BELUM DIVERIFIKASI: $f, repo gateway tidak ada"; continue; } ;; esac
  tail -n 1 "$f" | grep -q '^exit 0$' || { echo "GAGAL $f"; gagal=1; }
done
[ $gagal = 0 ] && echo "GERBANG 7 LULUS"
exit $gagal
