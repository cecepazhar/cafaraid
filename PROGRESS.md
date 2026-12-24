# Kemajuan CAFaraid

Status produk: **Pra-rilis, menunggu reviewer.** Semua aturan masih `draf`.

| Fase | Status | Bukti atau catatan |
|---|---|---|
| 0 Fondasi | **Lulus** | 238 tes workspace lulus, 0 gagal, clippy dan guard bersih, frontend check 0 error, 49 tes, build jadi. Bukti: `docs/bukti/fase-0/`. CI di GitHub BELUM DIVERIFIKASI (HB-06) |
| 1 Engine | **Lulus** | `tools/gerbang-1.sh` mencetak `GERBANG 1 LULUS`: 207 kasus uji, 68 aturan, 1.000.000 kasus acak, 200.000 keluarga per profil lawan Python tanpa beda, B5/B6/B7 terbukti, clippy bersih. Bukti: `docs/bukti/fase-1/` |
| 2 WASM dan cadangan | **Lulus** | `tools/gerbang-2.sh` mencetak `GERBANG 2 LULUS`: 10.207 kasus x 2 mode, 265.382 jawaban native dan WASM sama per byte, cadangan saling terbuka. Bukti: `docs/bukti/fase-2/` |
| 3 Komponen antarmuka | **Lulus** | 39 tes, svelte-check 0 error, axe tanpa pelanggaran serius di 22 layar x 2 tema, selesai hanya dengan keyboard. Bukti: `docs/bukti/fase-3/`, `docs/bukti/fase-4/web-playwright.txt` |
| 4 Web dan desktop | Web lulus, desktop sebagian | Web: UX-1 sampai UX-6, luring, rekaman jaringan tanpa data kasus, IndexedDB terenkripsi, cadangan web dan native saling terbuka, build produksi tanpa angka draf, 60 tangkapan layar diperiksa (`docs/bukti/fase-4/`). Desktop: versi debug berjalan. Installer Windows jadi (4,7 MB, belum ditandatangani, belum dipasang). Android BELUM DIVERIFIKASI (HB-02) |
| 5 Fitur berbayar | **Lulus** | `tools/gerbang-5.sh` mencetak `GERBANG 5 LULUS`: gratis, berbayar, kedaluwarsa, dan luring diuji lawan `gcc-mock`, halaman PDF diperiksa sebagai gambar. Pembelian belum ada (KP-36). Bukti: `docs/bukti/fase-5/` |
| 6 AI Gateway | **Lulus dengan catatan** | GW-1 sampai GW-7 lulus lawan PostgreSQL asli, bukan kontainer (HB-01). Repo lokal `../ca-ai-gateway`, bukti di `bukti/tes.txt`. Gemini asli dan Docker BELUM DIVERIFIKASI |
| 7 Fitur AI | **Lulus dengan model tiruan** | `tools/gerbang-7.sh` mencetak `GERBANG 7 LULUS`, termasuk alur aplikasi ke gateway asli dan PostgreSQL. Mutu model AI asli BELUM DIVERIFIKASI karena tidak ada kunci API. Bukti: `docs/bukti/fase-7/` |
| 8 Audit akhir | **Lulus dengan catatan** | Semua gerbang diulang dari clone baru, tiga kasus dan alur AI dicoba di jendela desktop. Laporan dan daftar kekurangan: [`docs/LAPORAN-AKHIR.md`](docs/LAPORAN-AKHIR.md). Bukti: `docs/bukti/fase-8/` |

Folder `docs/bukti/` hanya ada di komputer build (KP-30).

Keputusan: [`docs/KEPUTUSAN.md`](docs/KEPUTUSAN.md). Hambatan: [`docs/HAMBATAN.md`](docs/HAMBATAN.md).

## Langkah berikutnya

Semua fase sudah dikerjakan. Sisanya menunggu pemilik, lihat bagian 7 di [`docs/LAPORAN-AKHIR.md`](docs/LAPORAN-AKHIR.md).

## Menjalankan aplikasi desktop

Dari PowerShell, bukan Git Bash (Perl bawaan Git Bash tidak lengkap untuk OpenSSL):

    npm --prefix frontend run build
    $env:CARGO_TARGET_DIR="target/app"; cargo run -p caf-app --features aturan-draf

`aturan-draf` menampilkan angka dari aturan yang belum direview. Tanpa fitur itu, aplikasi tidak menampilkan angka.
