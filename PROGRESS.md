# Kemajuan CAFaraid

Status produk: **Pra-rilis, menunggu reviewer.** Semua aturan masih `draf`.

| Fase | Status | Bukti atau catatan |
|---|---|---|
| 0 Fondasi | **Lulus** | 238 tes workspace lulus, 0 gagal, clippy dan guard bersih, frontend check 0 error, 49 tes, build jadi. Bukti: `docs/bukti/fase-0/`. CI di GitHub BELUM DIVERIFIKASI |
| 1 Engine | **Lulus** | `tools/gerbang-1.sh` mencetak `GERBANG 1 LULUS`: 207 kasus uji, 68 aturan, 1.000.000 kasus acak, 200.000 keluarga per profil lawan Python tanpa beda, B5/B6/B7 terbukti, clippy bersih. Bukti: `docs/bukti/fase-1/` |
| 2 WASM dan cadangan | Kode ditulis | WASM `produksi` dan `draf` berhasil dibangun. Tes cadangan dan kesamaan native dengan WASM BELUM DIVERIFIKASI: belum dijalankan |
| 3 Komponen antarmuka | Hampir | 39 tes lulus (`docs/bukti/fase-3/vitest.txt`), svelte-check 0 error. Kasus contoh berjalan Input, Proses, Output di halaman uji `pnpm dev` port 4310. Tampilan 360 px tanpa geser samping. Axe dan jalur penuh dengan keyboard BELUM DIVERIFIKASI |
| 4 Web dan desktop | Desktop berjalan | `caf-app` debug terbangun dan dibuka di Windows, `/kasus` memakai wizard dengan engine native dan database terenkripsi. 3 tes penyimpanan dan 5 tes registri command lulus. Web belum dibuat. Playwright, build rilis Windows, dan Android BELUM DIVERIFIKASI |
| 5 Fitur berbayar | Belum | |
| 6 AI Gateway | Belum | |
| 7 Fitur AI | Belum | |
| 8 Audit akhir | Belum | |

Keputusan: [`docs/KEPUTUSAN.md`](docs/KEPUTUSAN.md). Hambatan: [`docs/HAMBATAN.md`](docs/HAMBATAN.md).

## Langkah berikutnya

1. Gerbang 2: JSON native sama persis dengan WASM (semua kasus uji dan 10.000 kasus acak), cadangan saling terbuka.
2. Sisa fase 3: axe dan penyelesaian hanya dengan keyboard.
3. Fase 4: versi web (IndexedDB terenkripsi, luring), Playwright UX-1 sampai UX-6, build rilis Windows.
4. Fase 5 sampai 8.

## Menjalankan aplikasi desktop

Dari PowerShell, bukan Git Bash (Perl bawaan Git Bash tidak lengkap untuk OpenSSL):

    npm --prefix frontend run build
    $env:CARGO_TARGET_DIR="target/app"; cargo run -p caf-app --features aturan-draf

`aturan-draf` menampilkan angka dari aturan yang belum direview. Tanpa fitur itu, aplikasi tidak menampilkan angka.
