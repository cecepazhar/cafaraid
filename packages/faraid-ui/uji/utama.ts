// Test page: the wizard with the real WebAssembly engine. Cases stay in sessionStorage.
import './utama.css';
import { mount } from 'svelte';
import { Wizard, type KasusTersimpan, type Penyimpanan } from '../src/lib';
import { mesinWasm } from '../src/lib/mesin-wasm';
import init, * as wasm from '../wasm/draf/faraid_wasm.js';
import alamat from '../wasm/draf/faraid_wasm_bg.wasm?url';

if (new URLSearchParams(location.search).has('gelap')) document.documentElement.classList.add('dark');
await init({ module_or_path: alamat });

const baca = (): KasusTersimpan[] => JSON.parse(sessionStorage.getItem('uji') ?? '[]');
const tulis = (k: KasusTersimpan[]) => sessionStorage.setItem('uji', JSON.stringify(k));
const acak = () => crypto.getRandomValues(new Uint8Array(40));
const simpanan: Penyimpanan = {
  daftar: async () => baca(),
  simpan: async (k) => tulis([...baca().filter((x) => x.id !== k.id), k]),
  hapus: async (id) => tulis(baca().filter((x) => x.id !== id)),
  cadangkan: async (sandi) =>
    wasm.enkripsi_cadangan(JSON.stringify({ dibuat: new Date().toISOString(), versi_aplikasi: 'uji', kasus: baca() }), sandi, acak()),
  pulihkan: async (berkas, sandi) => {
    const { kasus } = JSON.parse(wasm.dekripsi_cadangan(berkas, sandi)) as { kasus: KasusTersimpan[] };
    tulis([...baca().filter((x) => !kasus.some((k) => k.id === x.id)), ...kasus]);
    return kasus.length;
  }
};
mount(Wizard, { target: document.getElementById('app')!, props: { mesin: mesinWasm(wasm), simpanan } });
