# Hambatan

| ID | Hambatan | Akibat | Status |
|---|---|---|---|
| HB-01 | Docker tidak terpasang di komputer build | Gerbang 6 tidak bisa memakai kontainer PostgreSQL | Terbuka |
| HB-02 | Android SDK, NDK, dan Java tidak terpasang, dan lisensinya harus disetujui pemilik | APK Android belum dibangun | Terbuka |
| HB-03 | Komputer build dipakai beberapa proyek lain bersamaan, CPU 100% dan RAM hampir habis | Build dan tes jauh lebih lambat dari normal | Dipecah dan dibatasi |
| HB-04 | Bug kerangka: migrasi memakai satu nomor versi tertinggi. Setelah migrasi produk 1000 terpasang, migrasi kerangka baru (misalnya 0005) akan gagal | Tidak berdampak sekarang. Perlu diperbaiki di CAFramework sebelum menambah migrasi kerangka | Terbuka |
| HB-05 | Cacat CAUI: `Button` membuang `aria-label` kecuali ukuran ikon, judul `Modal` putih di tema terang (kontras 1,23), tombol tutupnya berbahasa Inggris | Diatasi di `faraid-ui` dengan teks tersembunyi dan `Dialog.svelte`. Perlu diperbaiki di CAUI | Diatasi di sini |
| HB-06 | GitHub Actions tidak menjalankan job apa pun: "account is locked due to a billing issue" | CI BELUM DIVERIFIKASI. Pemeriksaan yang sama dijalankan di komputer build | Menunggu pemilik |
