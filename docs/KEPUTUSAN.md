# Keputusan yang diambil tanpa bertanya

Setiap butir bisa dibalik. "Bawaan" berarti nilai bawaan yang sudah ditetapkan pemilik untuk pertanyaan terbuka.

## Aturan dan engine

| ID | Keputusan | Alasan |
|---|---|---|
| KP-01 | **KHI: saudara kandung bersama saudara seayah ditolak** (`X-08`) | Dokumen aturan tidak membatasi T-12 per profil, tetapi lampiran kebutuhan menandai U-14 "KHI menunggu pakar" dan tidak ada kasus uji KHI. Menolak lebih aman |
| KP-02 | **KHI: keadaan musytarakah ditolak** (`MS-03`) | Bab 7.2 hanya menyebut empat mazhab |
| KP-03 | **B7 (keponakan, paman, sepupu) digabung ke B8 bila ada anak laki-laki, ayah, atau kakek** | Spesifikasi layar meminta B7 dilewati bila ada anak laki-laki. Namun X-04 membuat KHI menolak kasus bila kerabat itu ada, jadi jawabannya mengubah hasil. Satu centang ringkas di B8 memenuhi keduanya, dan dibuktikan dengan brute force |
| KP-04 | Pembunuhan tidak sengaja dengan putusan hakim: ditolak juga di KHI | Bab 3 hanya menyebut empat mazhab. KHI 173 tidak tegas |
| KP-05 | Penganiayaan, percobaan, atau fitnah: ditolak di empat mazhab, terhalang di KHI bila ada putusan | KHI 173 menyebutnya, mazhab tidak dibahas di dokumen aturan |
| KP-06 | Anak di luar perkawinan: seluruh kasus ditolak | Tidak ada di dokumen aturan |
| KP-07 | Kerabat jauh dan cucu dari anak perempuan dianggap pasti terhalang hanya bila ada penerima sisa. Di KHI selalu ditolak | Bab 1 meminta penolakan bila ragu |
| KP-08 | Cicit hanya terhalang oleh anak atau cucu laki-laki. Buyut hanya bila ayah **dan** ibu hidup | Sama |
| KP-09 | Tidak ada ahli waris sama sekali: ditolak (`L-02`) | Baitul mal belum diatur di dokumen aturan |
| KP-10 | `HartaTidakCukup` menjadi status tersendiri | Diminta Bab 2, belum ada di kontrak `Hasil` |
| KP-11 | "Belum tahu" menghasilkan `Sementara` dengan daftar yang ditunggu, bila jawabannya bisa mengubah hasil | Spesifikasi layar 1.6 |
| KP-12 | Wasiat dan wasiat wajibah bersamaan: masing-masing dibatasi sepertiga, hasil `Sementara` | Bab 2 meminta `Sementara`, batas gabungan menunggu pakar |
| KP-13 | Status persetujuan dicatat per aturan **per profil** | Tiap profil punya reviewer sendiri |
| KP-14 | Penolakan tidak membawa angka apa pun, termasuk di langkah hitung | "Tanpa angka" berlaku untuk seluruh keluaran |
| KP-15 | Hibah kepada anak didukung engine sebagai catatan, tetapi tidak ditanyakan di wizard | Spesifikasi layar tidak punya pertanyaannya |

## Teknis

| ID | Keputusan | Alasan |
|---|---|---|
| KP-20 | `frontend` tetap memakai npm seperti hasil generator. Paket lain memakai pnpm | Lockfile dan CI bawaan memakai npm |
| KP-21 | Dokumen internal bawaan kerangka (`PRD_AUDIT.md`, `IDEA.md`) tidak ikut disalin | Bukan milik produk ini |
| KP-22 | Android SDK dan NDK tidak dipasang | Pemasangannya mengharuskan persetujuan lisensi Google atas nama pemilik |
| KP-23 | Penanda tahap wizard dibuat sendiri, bukan `Stepper` CAUI | Teks pembaca layar `Stepper` berbahasa Inggris dan CAUI tidak boleh diubah |
| KP-24 | Batas kasus gratis hanya menahan kasus baru. Mengubah, menghapus, mencadangkan, dan memulihkan tetap bebas | Data milik pengguna tidak boleh tersandera |
| KP-25 | Bahasa awal selalu Indonesia, apa pun bahasa Windows | `default_locale = "id"` di `app.toml`; bawaan kerangka mengikuti sistem operasi |
| KP-26 | Semua tombol AI bawaan kerangka disembunyikan | Obrolan AI kerangka tidak memeriksa jawabannya terhadap mesin hitung. Fitur AI produk ini dibuat sendiri (KP-39 sampai KP-46) |
| KP-27 | Kunci enkripsi web dibuat di browser dan tidak bisa diekspor. Tidak ada kata sandi | Kata sandi menambah layar sebelum pertanyaan pertama (UX-1). Akibatnya, siapa pun yang memakai browser yang sama bisa membuka kasus |
| KP-28 | Build web tanpa `FARAID_ATURAN=draf` selalu menyembunyikan angka draf | Bila pengaturan terlupa, hasilnya aman |
| KP-29 | Hitungan UX-2 memuat semua layar sebelum Output, termasuk Periksa dan Proses: tepat 18 | Tafsiran paling ketat dari "sampai ke Output" |
| KP-30 | Bukti di `docs/bukti/` disimpan di komputer build dan tidak dilacak Git | Guard `repository_hygiene` dan `AGENTS.md` melarang catatan internal di repo publik. Bukti bisa dibuat ulang dengan `tools/gerbang-*.sh` |
| KP-31 | Berkas khusus waris didaftarkan satu per satu di `guards/ratchet/genericity_baseline.txt` | Guard itu menjaga kerangka tetap generik. Repo ini adalah produknya, dan kata "keluarga" adalah istilah intinya. Berkas kerangka tetap dijaga |
| KP-32 | PDF ditulis dengan `pdf-writer` (MIT atau Apache-2.0) dan huruf bawaan Helvetica | Kecil, murni Rust, tanpa jaringan. Akibatnya nama dengan huruf di luar Latin ditolak dengan pesan, bukan dihilangkan diam-diam |
| KP-33 | Lisensi sekali beli menjadi Keluarga, langganan bertanggal menjadi Profesional | Kontrak billing kerangka hanya punya satu tingkat "Pro". Bila GCC nanti mengirim nama paket, cukup ubah `faraid_pro.rs` |
| KP-34 | Catatan musyawarah hanya dari hasil Final, dan hanya memuat ahli waris yang menerima bagian | Kesepakatan sebelum bagian diketahui tidak sesuai KHI 183 |
| KP-35 | Halaman paket bawaan kerangka diganti `PaketSaya.svelte` | Halaman lama menawarkan sinkron awan, uji coba, dan harga dolar yang tidak ada di produk ini |
| KP-36 | Belum ada tombol beli. Harga tampil hanya bila diisi lewat `VITE_HARGA_KELUARGA` dan `VITE_HARGA_PROFESIONAL` | Alur pembayaran belum tersedia. Tombol tanpa fungsi dilarang |
| KP-37 | Versi web tidak menampilkan fitur berbayar | Masuk akun dan pemeriksaan lisensi baru ada di desktop |
| KP-38 | Alamat GCC bawaan dikosongkan. Dibaca dari konfigurasi build | Alamat lama adalah milik kerangka dan tidak pernah diuji untuk produk ini |
| KP-39 | Pemeriksaan jawaban AI berjalan dua kali: di gateway sebelum kredit dipotong, dan di aplikasi sebelum ditampilkan | Bila pengembalian kredit bergantung pada laporan aplikasi, siapa pun bisa meminta kredit kembali. Kedua sisi memakai berkas uji yang sama (`vektor.json`) |
| KP-40 | Gateway memegang prompt sendiri dan hanya menerima satu pesan data | Kredit tidak bisa dipakai sebagai akses model mentah |
| KP-41 | Jawaban AI yang menyebut angka, persen, atau ID aturan di luar data orang itu ditolak seluruhnya | Lebih baik tidak ada penjelasan daripada penjelasan yang salah |
| KP-42 | Isian dari cerita hanya mengisi formulir lebih dulu. Setiap pertanyaan tetap dilewati, dan yang tidak disebut ditulis "Belum diketahui" | Tidak ada data masuk hitungan tanpa dikonfirmasi pengguna |
| KP-43 | Kata berhuruf besar yang tidak dikenal, nominal, nomor, dan alamat surel disamarkan otomatis. Pengguna bisa menambah nama | Penyaring kerangka tidak mengenali nama orang. Menyamarkan terlalu banyak lebih aman |
| KP-44 | Kunci AI milik pengguna disimpan di database SQLCipher, bukan keyring sistem | Kerangka tidak punya akses keyring. Kunci terhapus sendiri bila alamat penyedia diganti |
| KP-45 | Versi web belum punya fitur AI | Gateway butuh token akun, dan masuk akun baru ada di desktop |
| KP-46 | Biaya AI ditanyakan ke gateway dengan teks pengganti yang sama panjang | Tidak ada isi yang keluar sebelum pengguna setuju |
| KP-47 | Percobaan aplikasi desktop dijalankan lewat port debug lokal WebView2 dengan folder data terpisah | Tombol pilihan tidak bisa ditekan lewat kontrol layar di latar, dan mengambil alih layar pemilik tidak perlu |

## Bawaan

Batas 3 kasus gratis (dari konfigurasi), modul berbayar di repo yang sama, AI memakai penyedia tiruan bila tidak ada
key, tombol beli Android disembunyikan, logo sementara dari CAFramework, tanpa analitik, tanpa integrasi CACash.

Harga tidak ditulis di repo publik ini. Aplikasi membacanya dari konfigurasi build dan menandainya "harga usulan".
