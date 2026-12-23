#!/usr/bin/env bash
# The app's AI path against the real gateway: GCC mock -> signed licence token -> gateway -> PostgreSQL.
# Needs the ca-ai-gateway repository next to this one. Everything runs on this computer and stops at the end.
set -euo pipefail
cd "$(dirname "$0")/.."
GW="${GATEWAY:-../ca-ai-gateway}"
export CARGO_TARGET_DIR="${APP_TARGET:-target/app}" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
[ -d /c/Strawberry/perl/bin ] && export PATH="/c/Strawberry/perl/bin:$PATH"
T=$(mktemp -d); PIDS=()
# The gateway is asked to stop, not killed: it still has to stop PostgreSQL and remove its folder.
bersih() {
  touch "$T/berhenti"
  [ -n "${GWPID:-}" ] && wait "$GWPID" 2>/dev/null
  for p in "${PIDS[@]}"; do kill "$p" 2>/dev/null; done
  rm -rf "$T"
}
trap bersih EXIT
cargo build -q -p caf-core --example alur_gateway --features aturan-draf 2>&1 | grep -v LNK4099 || true
cargo build -q -p caf-xtask 2>&1 | grep -v LNK4099 || true
(cd "$GW" && go build -o "$T/lokal.exe" ./cmd/lokal)
X="$CARGO_TARGET_DIR/debug"
touch "$T/gcc.txt" "$T/gw.txt"
tunggu() { for _ in $(seq 60); do grep -q "$1" "$2" && return 0; sleep 1; done; cat "$2"; return 1; }

"$X/caf-xtask" gcc-mock --port 8791 > "$T/gcc.txt" 2>&1 & PIDS+=($!)
tunggu "Public Key" "$T/gcc.txt"
KUNCI=$(sed -n 's/.*Public Key (kid: gcc-2026-10): //p' "$T/gcc.txt" | tr -d '\r ')
RAHASIA=$(head -c 24 /dev/urandom | od -An -tx1 | tr -d ' \n')
AUTH_MODE=gcc GCC_PUBLIC_KEYS="gcc-2026-10:$KUNCI" GCC_HMAC_SECRET="$RAHASIA" BATAS_PER_MENIT=1000 \
  "$T/lokal.exe" -alamat 127.0.0.1:8792 -pg 54392 -berhenti "$(cygpath -m "$T/berhenti" 2>/dev/null || echo "$T/berhenti")" > "$T/gw.txt" 2>&1 & GWPID=$!
tunggu "siap di" "$T/gw.txt"

mkdir "$T/data"
printf '%s' "$KUNCI" > "$T/data/pro_pubkey.txt"
printf 'http://127.0.0.1:8791' > "$T/data/gcc_url.txt"
printf 'http://127.0.0.1:8792/v1' > "$T/data/ai_url.txt"
export FRD_DATA_DIR; FRD_DATA_DIR=$(cygpath -w "$T/data" 2>/dev/null || echo "$T/data")
AKUN=$("$X/examples/alur_gateway" masuk | tr -d '\r')
RAHASIA="$RAHASIA" AKUN="$AKUN" python - <<'P'
import hashlib, hmac, json, os, time, urllib.request
isi = json.dumps({"id": "bayar-uji", "pengguna_id": os.environ["AKUN"], "jenis": "beli", "jumlah": 60}).encode()
t = str(int(time.time()))
v = hmac.new(os.environ["RAHASIA"].encode(), t.encode() + b"." + isi, hashlib.sha256).hexdigest()
r = urllib.request.Request("http://127.0.0.1:8792/v1/internal/kredit", isi, {"X-CA-Tanda": f"t={t},v1={v}", "Content-Type": "application/json"})
print("kredit masuk:", urllib.request.urlopen(r).read().decode().strip())
P
"$X/examples/alur_gateway" pakai
if grep -q "Darmawan\|harta ke saya" "$T/gw.txt"; then echo "isi cerita ada di log gateway"; exit 1; fi
echo "ALUR GATEWAY LULUS"
