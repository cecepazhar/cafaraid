# Kemajuan CAFaraid

Status produk: **Pra-rilis, menunggu reviewer.** Semua aturan masih `draf`.

| Fase | Status | Bukti atau catatan |
|---|---|---|
| 0 Fondasi | **Lulus** | 238 tes workspace lulus, 0 gagal, clippy dan guard bersih, frontend check 0 error, 49 tes, build jadi. Bukti: `docs/bukti/fase-0/`. CI di GitHub BELUM DIVERIFIKASI (HB-06) |
| 1 Engine | **Lulus** | `tools/gerbang-1.sh` mencetak `GERBANG 1 LULUS`: 207 kasus uji, 68 aturan, 1.000.000 kasus acak, 200.000 keluarga per profil lawan Python tanpa beda, B5/B6/B7 terbukti, clippy bersih. Bukti: `docs/bukti/fase-1/` |
| 2 WASM dan cadangan | **Lulus** | `tools/gerbang-2.sh` mencetak `GERBANG 2 LULUS`: 10.207 kasus x 2 mode, 265.382 jawaban native dan WASM sama per byte, cadangan saling terbuka. Bukti: `docs/bukti/fase-2/` |
| 3 Komponen antarmuka | **Lulus** | 39 tes, svelte-check 0 error, axe tanpa pelanggaran serius di 22 layar x 2 tema, selesai hanya dengan keyboard. Bukti: `docs/bukti/fase-3/`, `docs/bukti/fase-4/web-playwright.txt` |
| 4 Web dan desktop | Web lulus, desktop sebagian | Web: UX-1 sampai UX-6, luring, rekaman jaringan tanpa data kasus, IndexedDB terenkripsi, cadangan web dan native saling terbuka, build produksi tanpa angka draf, 60 tangkapan layar diperiksa (`docs/bukti/fase-4/`). Desktop: versi debug berjalan. Installer Windows sedang dibangun. Android BELUM DIVERIFIKASI (HB-02) |
| 5 Fitur berbayar | Belum | |
| 6 AI Gateway | Belum | |
| 7 Fitur AI | Belum | |
| 8 Audit akhir | Belum | |

Folder `docs/bukti/` hanya ada di komputer build (KP-30).

Keputusan: [`docs/KEPUTUSAN.md`](docs/KEPUTUSAN.md). Hambatan: [`docs/HAMBATAN.md`](docs/HAMBATAN.md).

## Langkah berikutnya

1. Installer Windows: periksa hasil `tauri build`, pasang, dan coba satu kasus sampai hasil.
2. Fase 5: fitur berbayar, laporan PDF, catatan musyawarah.
3. Fase 6 sampai 8.

## Menjalankan aplikasi desktop

Dari PowerShell, bukan Git Bash (Perl bawaan Git Bash tidak lengkap untuk OpenSSL):

    npm --prefix frontend run build
    $env:CARGO_TARGET_DIR="target/app"; cargo run -p caf-app --features aturan-draf

`aturan-draf` menampilkan angka dari aturan yang belum direview. Tanpa fitur itu, aplikasi tidak menampilkan angka.
