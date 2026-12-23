import type { MesinFaraid } from './mesin';

/** Shape of the wasm-bindgen module built from crates/faraid-wasm. */
export interface ModulWasm {
  menampilkan_draf(): boolean;
  kasus_baru(): string;
  hitung(kasus: string, profil: string): string;
  bandingkan(kasus: string): string;
  pertanyaan_berikutnya(kasus: string): string;
  pertanyaan(kasus: string, id: string): string;
  rencana(kasus: string): string;
  ringkasan_harta(kasus: string, profil: string): string;
}

export function mesinWasm(m: ModulWasm): MesinFaraid {
  const j = JSON.stringify;
  return {
    menampilkanDraf: async () => m.menampilkan_draf(),
    kasusBaru: async () => JSON.parse(m.kasus_baru()),
    hitung: async (k, p) => JSON.parse(m.hitung(j(k), p)),
    bandingkan: async (k) => JSON.parse(m.bandingkan(j(k))),
    pertanyaanBerikutnya: async (k) => JSON.parse(m.pertanyaan_berikutnya(j(k))),
    pertanyaan: async (k, id) => JSON.parse(m.pertanyaan(j(k), id)),
    rencana: async (k) => JSON.parse(m.rencana(j(k))),
    ringkasanHarta: async (k, p) => JSON.parse(m.ringkasan_harta(j(k), p))
  };
}
