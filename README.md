# CAFaraid

> ## ⚠️ Aturan belum direview pakar
> **Jangan dipakai untuk membagi harta sungguhan.** Semua aturan hitung di repo ini masih berstatus `draf`.
> Belum ada dosen faraid atau hakim Pengadilan Agama yang menyetujuinya. Build produksi menyembunyikan semua
> angka dari aturan yang belum disetujui. Hanya build pengujian yang menampilkannya, dengan spanduk DRAF.

Kalkulator warisan Islam untuk keluarga Indonesia. Satu kasus dihitung menurut lima rujukan: KHI, Syafi'i,
Hanafi, Maliki, dan Hanbali. Setiap angka disertai alasannya, dan data tetap di perangkat pengguna.

**Status: pra-rilis, menunggu reviewer.** Kemajuan ada di [`PROGRESS.md`](PROGRESS.md).

## Prinsip

1. **Angka hanya dari engine.** AI tidak pernah menghitung bagian.
2. **Tidak menebak.** Kasus di luar aturan tertulis menghasilkan `TidakDidukung` beserta alasannya.
3. **Bisa diperiksa.** Aturan ada di [`docs/aturan.md`](docs/aturan.md), kasus uji di [`data/kasus-uji.json`](data/kasus-uji.json).

## Susunan repo

| Folder | Isi |
|---|---|
| `crates/faraid-core` | Engine hitung. Pecahan tepat, tanpa float, tanpa I/O |
| `crates/faraid-berkas` | Format cadangan terenkripsi `.cafaraid` |
| `crates/faraid-wasm` | Engine dan cadangan untuk browser |
| `crates/faraid-laporan` | Laporan PDF dan catatan musyawarah |
| `crates/faraid-ai` | Samaran nama, data yang dikirim ke AI, dan pemeriksa jawabannya |
| `crates/caf-*` | Kerangka aplikasi dari CAFramework (Tauri 2, SQLCipher) |
| `packages/faraid-ui` | Wizard dan tampilan hasil, dipakai aplikasi dan web |
| `frontend`, `web` | Tampilan aplikasi desktop, dan situs statis |
| `tools/pembanding` | Implementasi kedua dalam Python untuk memeriksa engine |

## Menjalankan

Prasyarat: Rust `1.98.1` (otomatis dari `rust-toolchain.toml`), Node.js LTS, dan pnpm.
[CAUI](https://github.com/cecepazhar/caui) harus ada **di samping** repo ini:

```bash
git clone https://github.com/cecepazhar/caui.git ../caui
cd ../caui && git checkout ebecdf0 && pnpm install --frozen-lockfile && pnpm run package
```

Tes engine:

```bash
cargo test -p faraid-core                          # build produksi: angka draf disembunyikan
cargo test -p faraid-core --features aturan-draf   # build pengujian: semua kasus uji
bash tools/gerbang-1.sh                            # gerbang lengkap, 1 juta kasus acak
```

## Lisensi

MIT. Lihat [`LICENSE`](LICENSE). Atribusi proyek asal ada di [`NOTICE`](NOTICE).
