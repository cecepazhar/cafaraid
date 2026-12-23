// Runs every case printed by `jejak banding` through the WebAssembly engine and compares each
// answer byte for byte. Also opens a native backup in WebAssembly and the other way round.
// Usage: jejak banding 0 2500 | node bandingkan.mjs banding <draf|produksi>
//        node bandingkan.mjs cadangan <path to jejak> <folder for temporary files>
import { spawnSync } from 'node:child_process';
import { randomFillSync } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import { pathToFileURL } from 'node:url';

const [mode, a, b] = process.argv.slice(2);
const akar = join(import.meta.dirname, '../../packages/faraid-ui/wasm');
async function muat(jenis) {
  const m = await import(pathToFileURL(join(akar, jenis, 'faraid_wasm.js')).href);
  m.initSync({ module: readFileSync(join(akar, jenis, 'faraid_wasm_bg.wasm')) });
  return m;
}
const coba = (f) => {
  try {
    return `=${f()}`;
  } catch (e) {
    return `!${e.message}`;
  }
};

if (mode === 'banding') {
  const m = await muat(a);
  const PROFIL = ['khi', 'syafii', 'hanafi', 'maliki', 'hanbali'];
  let kasus = 0, jawaban = 0, beda = 0, harap = [];
  for await (const baris of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
    if (baris[0] === 'K') {
      if (harap.length) throw new Error('jawaban kurang');
      const k = baris.slice(1);
      harap = [
        ...PROFIL.flatMap((p) => [() => m.hitung(k, p), () => m.ringkasan_harta(k, p)]),
        () => m.bandingkan(k), () => m.rencana(k), () => m.pertanyaan_berikutnya(k)
      ];
      kasus++;
      continue;
    }
    const wasm = coba(harap.shift());
    jawaban++;
    if (wasm !== baris && beda++ < 3) console.log(`BEDA\n native ${baris.slice(0, 400)}\n wasm   ${wasm.slice(0, 400)}`);
  }
  console.log(`${a}: kasus ${kasus}, jawaban ${jawaban}, beda ${beda}`);
  process.exit(beda || !kasus || harap.length ? 1 : 0);
}

const SANDI = 'sandi-uji-gerbang-2';
const m = await muat('produksi');
const jejak = (...arg) => {
  const r = spawnSync(a, arg, { encoding: 'utf8' });
  if (r.status) throw new Error(r.stderr);
  return r.stdout.trimEnd();
};
const pastikan = (nama, x) => {
  console.log(`${x ? 'lulus' : 'GAGAL'}: ${nama}`);
  if (!x) process.exitCode = 1;
};
const dariNative = join(b, 'native.cafaraid'), dariWasm = join(b, 'wasm.cafaraid');
const asli = jejak('tulis', dariNative);
pastikan('cadangan native dibuka WASM, isi sama persis', m.dekripsi_cadangan(readFileSync(dariNative), SANDI) === asli);
writeFileSync(dariWasm, m.enkripsi_cadangan(asli, SANDI, randomFillSync(new Uint8Array(40))));
pastikan('cadangan WASM dibuka native, isi sama persis', jejak('baca', dariWasm) === asli);
const rusak = readFileSync(dariWasm);
rusak[rusak.length - 1] ^= 1;
pastikan('berkas yang diubah ditolak', coba(() => m.dekripsi_cadangan(rusak, SANDI)).startsWith('!'));
pastikan('kata sandi salah ditolak', coba(() => m.dekripsi_cadangan(readFileSync(dariWasm), 'bukan-sandinya')).startsWith('!'));
