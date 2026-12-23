"""Compares the Rust engine with faraid.py. Reads `kasus_acak` output on stdin.

Usage: kasus_acak 0 200000 | python tools/pembanding/bandingkan.py
"""
import json
import sys
from collections import Counter

from faraid import PROFIL, hitung


def main():
    beda, status, baris = 0, Counter(), 0
    for teks in sys.stdin:
        x = json.loads(teks)
        baris += 1
        for profil, rust in zip(PROFIL, x["hasil"], strict=True):
            if "b" in rust:
                rust["b"] = {k: (p, r) for k, p, r in rust["b"]}
            py = hitung(x["kasus"], profil)
            status[rust["s"]] += 1
            if py != rust:
                beda += 1
                if beda <= 10:
                    print("BEDA", x["benih"], profil, json.dumps(x["kasus"]["ahli"]), x["kasus"]["dikeluarkan"], "\n  rust", rust, "\n  py  ", py)
    print(f"keluarga {baris}, perbandingan {baris * len(PROFIL)}, beda {beda}, status {dict(status)}")
    return 1 if beda or not baris else 0


if __name__ == "__main__":
    sys.exit(main())
