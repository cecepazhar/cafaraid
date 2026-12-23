# 02. Spesifikasi aturan engine (`faraid-core`)

Versi aturan: `0.2.0-draf`. **Seluruh aturan di sini belum direview pakar.** Status awal setiap aturan adalah `draf`.

Jika dokumen ini berbeda dengan `03-kasus-uji.json`, berhenti di aturan itu, catat di `docs/KEPUTUSAN.md`, dan beri status `TidakDidukung`. Jangan mengubah kasus uji.

## 1. Kode ahli waris

| Kode | Arti | Kode | Arti |
|---|---|---|---|
| H | Suami | FB / FS | Saudara / saudari kandung |
| W | Istri (1 sampai 4) | CB / CS | Saudara / saudari seayah |
| S / D | Anak laki-laki / perempuan | U | Saudara atau saudari seibu |
| SS / SD | Cucu laki-laki / perempuan dari anak laki-laki | NB / NA | Anak laki-laki dari saudara kandung / seayah |
| F / M | Ayah / ibu | PB / PA | Paman kandung / seayah dari pihak ayah |
| GF | Kakek dari ayah | QB / QA | Anak laki-laki dari PB / PA |
| GMm / GMp | Ibu dari ibu / ibu dari ayah | | |

Kerabat lain, seperti cucu dari anak perempuan, cicit, buyut, bibi, dan kerabat jauh, dapat diinput tetapi menghasilkan `TidakDidukung` **bila tidak ada ahli waris lain yang pasti menghalangi mereka**. Jika ragu, kembalikan `TidakDidukung`.

## 2. Tahap harta

```
peninggalan      = harta_pribadi + harta_bersama / 2 + piutang_tertagih
setelah_kewajiban = peninggalan - biaya_sakit - biaya_jenazah - hutang
jika < 0         -> HartaTidakCukup { kekurangan }
batas            = lantai(setelah_kewajiban / 3)
wasiat           = semua setuju ? min(total, setelah_kewajiban) : min(total, batas)
warisan_bersih   = setelah_kewajiban - wasiat
```

- Harta bersama ganjil: separuh pewaris dibulatkan ke bawah, dan selisih Rp1 dilaporkan.
- Pasangan sudah tidak ada: harta bersama wajib 0.
- Wasiat kepada ahli waris tanpa persetujuan semua ahli waris: 0.
- Wasiat non-ahli waris di atas batas tanpa persetujuan: dikurangi sebanding antar penerima.
- Piutang ragu: tidak dihitung, tampil sebagai catatan.
- Wasiat wajibah: hanya di profil KHI, butuh isian nominal dari pengguna, maksimal `batas`. Bila ada bersama wasiat biasa, hasil `Sementara`.
- Hibah kepada anak: catatan saja, tidak mengubah hitungan.

## 3. Penyaringan orang

Keluarkan dengan alasan, sebelum hajb: wafat lebih dulu dari pewaris, bukan Muslim, sudah bercerai, atau terhalang karena perbuatan terhadap pewaris.

`TidakDidukung` untuk seluruh kasus: janin, orang hilang, wafat bersamaan, ahli waris wafat sebelum pembagian, khuntsa, masa iddah, talak saat sakit parah, dan pembunuhan tidak sengaja di empat mazhab. Penyebutan "terhalang" di KHI hanya bila pengguna menyatakan ada putusan hakim berkekuatan tetap.

## 4. Urutan algoritma

Urutan ini penting. Dua bug nyata pernah muncul karena urutan salah dan karena bilangan desimal.

1. Hitung jumlah saudara **sebelum** hajb. Ibu turun ke 1/6 bila ada dua saudara atau lebih, walaupun mereka terhalang.
2. Tolak kasus X-01 sampai X-04 dan keadaan Bab 3.
3. Terapkan hajb nomor 1 sampai 7. **Lalu periksa X-05**, baru terapkan nomor 8 sampai 12. Jika terbalik, saudara seayah hilang lebih dulu dan kasus kakek yang diperselisihkan diam-diam mendapat angka.
4. Tetapkan bagian tetap.
5. Tetapkan penerima sisa.
6. Musytarakah, 'aul, atau radd.
7. Bagi per orang dan bulatkan.

## 5. Hajb

Berlaku berurutan:

1. Ayah hidup: GF terhalang. GMp terhalang, kecuali profil Hanbali.
2. Ibu hidup: GMm dan GMp terhalang.
3. S ada: SS dan SD terhalang.
4. S, D, SS, SD, F, atau GF ada: U terhalang.
5. S, SS, atau F ada: FB, FS, CB, CS terhalang.
6. Profil Hanafi: GF ada, maka FB, FS, CB, CS terhalang.
7. Profil KHI: S **atau D** ada, maka FB, FS, CB, CS terhalang.
8. FB ada: CB dan CS terhalang.
9. FS menerima sisa bersama D atau SD: CB dan CS terhalang.
10. Dua FS atau lebih dan tidak ada CB: CS terhalang.
11. Dua D atau lebih dan tidak ada SS: SD terhalang.
12. NB, NA, PB, PA, QB, QA terhalang oleh S, SS, F, GF, FB, CB, serta oleh FS atau CS yang menerima sisa. Di antara mereka, yang lebih dulu dalam urutan menghalangi yang berikutnya.

## 6. Bagian tetap

`keturunan` = S, D, SS, atau SD yang ada.

| ID | Penerima | Keadaan | Bagian |
|---|---|---|---|
| T-01 | H | tanpa / dengan keturunan | 1/2 / 1/4 |
| T-02 | W, total kelompok | tanpa / dengan keturunan | 1/4 / 1/8 |
| T-03 | M | keturunan ada, atau saudara >= 2 | 1/6 |
| T-04 | M | bersama F dan pasangan, bukan T-03 | (1 - bagian pasangan) / 3 |
| T-05 | M | selain itu | 1/3 |
| T-06 | GMm, GMp, total | tidak terhalang | 1/6 dibagi rata |
| T-07 | F | keturunan ada | 1/6 |
| T-08 | GF | keturunan ada, tanpa saudara yang berhak | 1/6 |
| T-09 | D | tanpa S: satu / lebih | 1/2 / 2/3 |
| T-10 | SD | tanpa SS: tanpa D satu / lebih; dengan satu D | 1/2 / 2/3; 1/6 |
| T-11 | FS | tanpa FB, tanpa D dan SD, tanpa GF: satu / lebih | 1/2 / 2/3 |
| T-12 | CS | tanpa CB, D, SD, GF: tanpa FS satu / lebih; dengan satu FS | 1/2 / 2/3; 1/6 |
| T-13 | U | tidak terhalang: satu / lebih | 1/6 / 1/3 dibagi rata |

T-04 tidak berlaku bila yang ada kakek, bukan ayah.

## 7. Penerima sisa

Ambil kelompok pertama yang ada:

1. S bersama D, laki-laki 2 : perempuan 1
2. SS bersama SD, 2 : 1
3. F, ditambahkan ke T-07 bila ada
4. GF tanpa saudara yang berhak, ditambahkan ke T-08 bila ada
5. GF bersama saudara: Bab 7.1
6. FB bersama FS, 2 : 1
7. FS, bila ada D atau SD
8. CB bersama CS, 2 : 1
9. CS, bila ada D atau SD
10. NB, NA, PB, PA, QB, QA, sesuai urutan

Sisa negatif dianggap nol. Kelompok yang menerima nol tetap tampil dengan alasan "bagian tetap sudah menghabiskan harta".

### 7.1 Kakek bersama saudara (Syafi'i, Maliki, Hanbali)
Hanya untuk satu jenis saudara, kandung saja atau seayah saja.

```
r = 1 - jumlah bagian tetap (kakek tidak dihitung di dalamnya)
n = 2 + 2 x saudara laki-laki + saudara perempuan
tanpa bagian tetap : kakek = maks(2r/n, 1/3)
dengan bagian tetap: kakek = maks(2r/n, r/3, 1/6)
jika kakek >= r    : TidakDidukung
sisanya untuk saudara, 2 : 1
```

### 7.2 Musytarakah (Syafi'i, Maliki)
Syarat: ada H, ada M atau nenek, U >= 2, FB >= 1, tidak ada keturunan, ayah, atau kakek, dan sisa = 0. Maka 1/3 milik U dibagi rata kepada U, FB, dan FS per orang tanpa beda jenis kelamin. Hanafi dan Hanbali: FB tidak mendapat bagian. Hanbali diberi catatan "sumber berselisih".

### 7.3 'Aul dan radd
- Jumlah > 1: setiap bagian dibagi jumlah.
- Jumlah < 1 dan tidak ada penerima sisa:
  - KHI: sisa dibagi sebanding kepada semua, termasuk pasangan.
  - Empat mazhab: sisa dibagi sebanding kepada semua selain pasangan.
  - Syafi'i dan Maliki diberi catatan bahwa pendapat awal menyerahkan sisa ke baitul mal.
  - Hanya ada pasangan: empat mazhab `Sementara`, sisa belum ditentukan. KHI `TidakDidukung`.

## 8. Tidak didukung sampai pakar memutuskan

| ID | Keadaan | Profil |
|---|---|---|
| X-01 | SS atau SD, atau anak dari ahli waris yang wafat lebih dulu | KHI |
| X-02 | GF | KHI |
| X-03 | GMm atau GMp | KHI |
| X-04 | NB sampai QA | KHI |
| X-05 | GF bersama saudara kandung dan seayah sekaligus | Syafi'i, Maliki, Hanbali |
| X-06 | Akdariyah, atau kakek menghabiskan sisa | Syafi'i, Maliki, Hanbali |
| X-07 | Hanya pasangan | KHI |

**Penyaringan aman.** X-01 sampai X-04 tetap ditolak walaupun kerabat itu tampak terhalang, kecuali GF saat ayah hidup, dan nenek saat ibu hidup. Dua pengecualian ini juga berstatus `draf`.

## 9. Pembulatan
- `per_orang = lantai(pecahan x warisan_bersih)`.
- `sisa_pembulatan = warisan_bersih - jumlah`. Selalu ditampilkan, tidak pernah dibagikan otomatis.

## 10. Bentuk keluaran
Setiap hasil memuat:
- `versi_engine`, `versi_aturan`, `profil`, `status_review`
- `penerima[]`: kode, jumlah orang, pecahan kelompok, pecahan per orang, rupiah per orang, ID aturan
- `terhalang[]`: kode, penghalang, ID aturan
- `langkah[]`: urutan, ID, kalimat awam (id), nilai sebelum dan sesudah
- `catatan[]`: perbedaan pendapat yang relevan
- `sisa_pembulatan`

## 11. Status aturan dan build

| Build | Aturan `draf` | Aturan `disetujui` |
|---|---|---|
| Pengujian (`--features aturan-draf`) | Menampilkan angka dengan spanduk tetap "DRAF, belum direview pakar" | Normal |
| Produksi (bawaan) | `TidakDidukung` | Normal |

Agent dev **tidak boleh** mengubah status menjadi `disetujui`. Hanya pemilik yang boleh, berdasarkan surat reviewer.

## 12. Properti yang selalu benar
1. Jumlah pecahan ditambah sisa yang belum ditentukan tepat 1.
2. Tidak ada pecahan negatif.
3. Urutan input tidak memengaruhi hasil.
4. Orang terhalang tidak pernah muncul sebagai penerima.
5. Jumlah rupiah ditambah sisa pembulatan tepat sama dengan warisan bersih.
6. Tidak ada panic untuk input apa pun.
7. Hasil native dan WASM identik.
