# Laporan akhir CAFaraid

Status: **Pra-rilis, menunggu reviewer.** Tanggal: 24 Desember 2026.

## 1. Kesimpulan

Kalkulator waris sudah berjalan dari pertanyaan pertama sampai hasil, di web dan di desktop Windows versi uji.
Dokumen PDF, paket, dan bantuan AI juga berjalan, tetapi hanya diuji dengan server dan model tiruan di komputer build.
Produk ini belum boleh dipakai umum: semua aturan masih `draf`, dan Android, CI, server lisensi asli, serta model AI asli belum pernah diuji.

## 2. Gerbang

Folder `docs/bukti/` hanya ada di komputer build. Bukti fase 8 berasal dari clone baru.

| Gerbang | Hasil | Bukti |
|---|---|---|
| 0 Fondasi | Lulus di komputer build. CI GitHub belum diverifikasi | `fase-0/`, `fase-8/{tes,clippy,guard,deny}.txt` |
| 1 Engine | Lulus: 207 kasus uji, 1 juta kasus acak, 200.000 keluarga per rujukan dibandingkan dengan hitungan kedua dalam Python | `fase-1/`, `fase-8/gerbang-1.txt` |
| 2 WASM dan cadangan | Lulus: jawaban versi desktop dan browser sama persis | `fase-2/`, `fase-8/gerbang-2.txt` |
| 3 Wizard | Lulus | `fase-3/`, `fase-8/gerbang-7.txt` |
| 4 Web dan perangkat | Web lulus. Desktop versi uji lulus. Installer jadi, tetapi belum dipasang. Android belum diverifikasi | `fase-4/`, `fase-8/web-*.txt`, `fase-8/desktop/` |
| 5 Fitur berbayar | Lulus dengan server lisensi tiruan. Pembelian belum ada | `fase-5/`, `fase-8/gerbang-5.txt` |
| 6 AI Gateway | Lulus dengan PostgreSQL asli dan model tiruan. Docker dan Gemini asli belum diverifikasi | `ca-ai-gateway/bukti/tes.txt` |
| 7 Bantuan AI | Lulus dengan model tiruan. Mutu model asli belum diverifikasi | `fase-7/`, `fase-8/gerbang-7.txt` |
| 8 Audit akhir | Lulus, dengan kekurangan di bagian 4 | `fase-8/` |

## 3. Yang berfungsi

| Fitur | Status |
|---|---|
| F-01 Wizard Input, Proses, Output | Berfungsi. Uji waktu oleh orang awam belum dilakukan |
| F-02 Lima rujukan | Berfungsi, semua kasus uji lolos. Belum ada persetujuan pakar |
| F-03 Langkah hitung dan alasannya | Berfungsi |
| F-04 Bandingkan rujukan | Berfungsi |
| F-05 Simpan kasus, maksimal 3 gratis | Berfungsi, terenkripsi |
| F-06 Laporan PDF | Berfungsi di desktop |
| F-07 Cadangan terenkripsi | Berfungsi antara desktop dan web. Android belum diuji |
| F-08 Catatan musyawarah | Berfungsi di desktop |
| F-09 Banyak kasus dan identitas lembaga | Berfungsi di desktop |
| F-10 AI menjelaskan hasil | Berfungsi di desktop dengan model tiruan |
| F-11 AI mengisi dari cerita | Berfungsi di desktop dengan model tiruan |

UX-1 sampai UX-6 lulus lewat tes browser. UX-7 (8 dari 10 orang awam selesai di bawah 5 menit) harus diuji pemilik.
GW-1 sampai GW-7 lulus.

Tiga kasus dijalankan lewat layar desktop:

| Kasus | Hasil |
|---|---|
| Istri, ibu, satu anak laki-laki, satu anak perempuan, warisan Rp500 juta | 1/8, 1/6, 17/36, 17/72. Cocok dengan hitungan tangan |
| Harta Rp50 juta, kewajiban Rp100 juta | Tidak ada yang dibagi. Kekurangan Rp50 juta ditampilkan |
| Almarhum bukan Muslim | Ditolak dengan penjelasan, tanpa angka |

Percobaan desktop ini menemukan satu bug yang lolos dari tes: pengaturan AI tidak bisa dibuka atau disimpan. Bug itu
sudah diperbaiki dan sekarang dijaga satu tes. Audit juga menemukan build tanpa modul berbayar yang gagal dikompilasi,
dan itu juga sudah diperbaiki.

### Menjalankan

Desktop, dari PowerShell:

```powershell
npm --prefix frontend run build
$env:CARGO_TARGET_DIR="target/app"; cargo run -p caf-app --features aturan-draf
```

Web:

```bash
bash tools/bangun-wasm.sh
cd web && FARAID_ATURAN=draf pnpm run build && pnpm run preview   # http://127.0.0.1:4320
```

Tanpa `aturan-draf` atau `FARAID_ATURAN=draf`, aplikasi tidak menampilkan angka apa pun. Itu disengaja sampai aturannya
disetujui, dan sudah diuji pada build web produksi.

## 4. Yang belum selesai atau belum diverifikasi

| Hal | Alasan |
|---|---|
| Persetujuan pakar atas semua aturan | Hanya reviewer yang boleh menyetujui |
| Android | SDK belum terpasang dan lisensinya harus disetujui pemilik |
| CI GitHub | Akun GitHub terkunci karena masalah tagihan |
| Pembelian | Belum ada alur pembayaran. Tombol beli disembunyikan |
| Server lisensi asli | Hanya diuji dengan server tiruan |
| Mutu AI dan harga token asli | Tidak ada kunci API di komputer build. 200 kasus penilaian baru dijalankan dengan jawaban tiruan, jadi angkanya bukan ukuran mutu AI |
| Docker untuk gateway | Docker tidak terpasang |
| Gateway di repositori jarak jauh | Baru ada sebagai repo lokal |
| Installer Windows | Belum ditandatangani dan belum dicoba dipasang. Dibuat sebelum fitur berbayar dan AI selesai, jadi perlu dibuat ulang |
| Fitur berbayar dan AI di web | Masuk akun baru ada di desktop. Tombolnya disembunyikan |
| Nama berhuruf non-Latin di PDF | Ditolak dengan pesan, belum didukung |
| Logo | Masih logo sementara dari kerangka |
| Halaman Pengaturan | Masih memuat tab bawaan kerangka yang tidak diperlukan pengguna awam |

## 5. Keputusan yang diambil tanpa bertanya

Daftar lengkap ada di [`KEPUTUSAN.md`](KEPUTUSAN.md). Yang paling berpengaruh:

- KP-01 dan KP-02: dua keadaan di rujukan KHI ditolak karena dasarnya belum jelas.
- KP-24: batas gratis hanya menahan kasus baru. Kasus lama selalu bisa dibuka dan dicadangkan.
- KP-27: versi web tidak memakai kata sandi. Siapa pun yang memakai browser yang sama bisa membuka kasusnya.
- KP-33: lisensi sekali beli dianggap Paket Keluarga, dan langganan dianggap Profesional.
- KP-39 dan KP-41: jawaban AI yang tidak cocok dengan mesin hitung ditolak seluruhnya, dan kreditnya tidak dipotong.
- KP-44: kunci AI milik pengguna disimpan di database terenkripsi, bukan di penyimpanan kunci Windows.

## 6. Aturan dan kasus uji yang perlu diperiksa pakar

Tidak ada nilai kasus uji yang diubah, dan tidak ada kasus uji yang terbukti salah. Yang perlu jawaban pakar:

| Hal | Perilaku sekarang |
|---|---|
| Saudara kandung bersama saudara seayah menurut KHI | Ditolak. Tidak ada kasus uji KHI untuk ini (KP-01) |
| Musytarakah menurut KHI | Ditolak (KP-02) |
| Keponakan, paman, atau sepupu menurut KHI | Ditolak, juga saat ada anak laki-laki yang menutup mereka (KP-03) |
| Pembunuhan tidak sengaja, penganiayaan, atau fitnah | Ditolak di sebagian rujukan (KP-04, KP-05) |
| Wasiat bersamaan dengan wasiat wajibah | Masing-masing dibatasi sepertiga, hasil sementara (KP-12) |

## 7. Tindakan pemilik

1. Minta dosen faraid atau hakim Pengadilan Agama memeriksa aturan, dimulai dari bagian 6.
2. Selesaikan masalah tagihan GitHub supaya CI berjalan.
3. Uji wizard dengan 10 orang awam (UX-7).
4. Putuskan HB-09: pembeli sekali bayar tetap harus terhubung ke internet tiap 7 hari, atau tidak.
5. Siapkan server lisensi asli dan alur pembayaran, lalu isi alamatnya di `app.toml`.
6. Siapkan kunci Gemini dan server untuk gateway, lalu jalankan penilaian 200 kasus dengan model asli.
7. Pasang Android SDK dan setujui lisensinya, lalu bangun APK.
8. Siapkan sertifikat tanda tangan Windows, lalu buat dan coba installer baru.
9. Perbaiki empat bug kerangka dan CAUI yang dicatat di [`HAMBATAN.md`](HAMBATAN.md): HB-04, HB-05, HB-07, dan HB-08.
