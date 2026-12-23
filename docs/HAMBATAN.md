# Hambatan

| ID | Hambatan | Akibat | Status |
|---|---|---|---|
| HB-01 | Docker tidak terpasang di komputer build | Gerbang 6 memakai PostgreSQL asli yang dijalankan langsung, bukan kontainer. `Dockerfile` dan `compose.yaml` BELUM DIVERIFIKASI | Terbuka |
| HB-02 | Android SDK, NDK, dan Java tidak terpasang, dan lisensinya harus disetujui pemilik | APK Android belum dibangun | Terbuka |
| HB-03 | Komputer build dipakai beberapa proyek lain bersamaan, CPU 100% dan RAM hampir habis | Build dan tes jauh lebih lambat dari normal | Dipecah dan dibatasi |
| HB-04 | Bug kerangka: migrasi memakai satu nomor versi tertinggi. Setelah migrasi produk 1000 terpasang, migrasi kerangka baru (misalnya 0005) akan gagal | Tidak berdampak sekarang. Perlu diperbaiki di CAFramework sebelum menambah migrasi kerangka | Terbuka |
| HB-05 | Cacat CAUI: `Button` membuang `aria-label` kecuali ukuran ikon, judul `Modal` putih di tema terang (kontras 1,23), tombol tutupnya berbahasa Inggris | Diatasi di `faraid-ui` dengan teks tersembunyi dan `Dialog.svelte`. Perlu diperbaiki di CAUI | Diatasi di sini |
| HB-06 | GitHub Actions tidak menjalankan job apa pun: "account is locked due to a billing issue" | CI BELUM DIVERIFIKASI. Pemeriksaan yang sama dijalankan di komputer build | Menunggu pemilik |
| HB-07 | Bug kerangka: berkas `pro_pubkey.txt` di folder data bisa mengganti kunci publik lisensi, juga di versi rilis. Siapa pun bisa membuat lisensi sendiri | Di sini hanya berlaku di versi debug. Perlu diperbaiki di CAFramework | Diatasi di sini |
| HB-08 | Bug kerangka: `pro_account` selalu melaporkan `entitled: true`, dan token baru disimpan tanpa diperiksa | Diperbaiki di sini. Perlu diperbaiki di CAFramework | Diatasi di sini |
| HB-09 | Kontrak billing kerangka meminta pemeriksaan daring tiap 7 hari, juga untuk pembelian sekali bayar | Pembeli Paket Keluarga yang luring lebih dari 7 hari melihat pesan "perlu diperiksa ulang". Kasus dan cadangan tetap terbuka | Menunggu keputusan pemilik |
