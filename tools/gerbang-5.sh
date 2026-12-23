#!/usr/bin/env bash
# Gate 5: plans (free, paid, expired, offline) against gcc-mock, the PDF documents, and the plan UI.
# Usage: tools/gerbang-5.sh [case.json logo.jpg]   With arguments it also renders sample PDFs.
set -uo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
BUKTI="${BUKTI:-docs/bukti/fase-5}"; mkdir -p "$BUKTI"
catat() { local nama=$1; shift; { echo "\$ $*"; "$@" 2>&1 | grep -v LNK4099; echo "exit ${PIPESTATUS[0]}"; } > "$BUKTI/$nama.txt"; }
[ -d /c/Strawberry/perl/bin ] && export PATH="/c/Strawberry/perl/bin:$PATH"
faraid() { CARGO_TARGET_DIR=target/faraid "$@"; }
app() { CARGO_TARGET_DIR="${APP_TARGET:-target/app}" "$@"; }
{
  catat laporan faraid cargo test -p faraid-laporan --features aturan-draf
  catat laporan-clippy faraid cargo clippy -p faraid-laporan --all-targets --features aturan-draf -- -D warnings
  if [ $# = 2 ]; then
    catat cetak faraid cargo run -q -p faraid-laporan --features aturan-draf --example cetak -- "$1" "$BUKTI" "$2"
    catat gambar python tools/render-pdf.py "$BUKTI/halaman" "$BUKTI/laporan.pdf" "$BUKTI/catatan.pdf"
  fi
} &
{ catat ui pnpm --dir packages/faraid-ui test; catat ui-check pnpm --dir packages/faraid-ui check; } &
{ catat frontend npm --prefix frontend run test; catat frontend-check npm --prefix frontend run check; } &
{
  catat paket-draf app cargo test -p caf-core --features aturan-draf --test paket_tests
  catat paket app cargo test -p caf-core --test paket_tests
} &
wait
gagal=0
for f in laporan laporan-clippy ui ui-check frontend frontend-check paket-draf paket; do
  tail -n 1 "$BUKTI/$f.txt" | grep -q '^exit 0$' || { echo "GAGAL $f"; gagal=1; }
done
[ $gagal = 0 ] && echo "GERBANG 5 LULUS"
exit $gagal
