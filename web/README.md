# CAFaraid di browser

Situs statis. Engine berjalan sebagai WebAssembly, kasus tersimpan terenkripsi di IndexedDB, dan situs tetap
jalan tanpa internet setelah dibuka sekali.

```bash
bash ../tools/bangun-wasm.sh          # sekali, dan setiap kali engine berubah
pnpm install
pnpm run build                        # produksi: aturan yang belum disetujui tidak menampilkan angka
FARAID_ATURAN=draf pnpm run build     # untuk penguji dan reviewer
pnpm run preview                      # http://127.0.0.1:4320
pnpm exec playwright test             # butuh build draf. PW_KANAL=msedge memakai Edge yang sudah terpasang
```

Isi folder `build/` bisa diletakkan di hosting statis mana pun dengan HTTPS.
