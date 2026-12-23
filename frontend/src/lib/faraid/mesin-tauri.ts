import type { KasusTersimpan, MesinFaraid, Penyimpanan } from '$faraid';
import * as b from '$lib/api/generated_bindings';

const j = JSON.stringify;

/** The native engine. Every answer is parsed as is, nothing is computed here. */
export const mesinTauri: MesinFaraid = {
  menampilkanDraf: () => b.invoke_faraidMenampilkanDraf(),
  kasusBaru: async () => JSON.parse(await b.invoke_faraidKasusBaru()),
  hitung: async (k, p) => JSON.parse(await b.invoke_faraidHitung(j(k), p)),
  bandingkan: async (k) => JSON.parse(await b.invoke_faraidBandingkan(j(k))),
  pertanyaanBerikutnya: async (k) => JSON.parse(await b.invoke_faraidPertanyaanBerikutnya(j(k))),
  pertanyaan: async (k, id) => JSON.parse(await b.invoke_faraidPertanyaan(j(k), id)),
  rencana: async (k) => JSON.parse(await b.invoke_faraidRencana(j(k))),
  ringkasanHarta: async (k, p) => JSON.parse(await b.invoke_faraidRingkasanHarta(j(k), p))
};

/** Cases in the encrypted SQLCipher database. */
export const simpananTauri: Penyimpanan = {
  daftar: () => b.invoke_kasusDaftar() as Promise<KasusTersimpan[]>,
  simpan: (k) => b.invoke_kasusSimpan(k),
  hapus: (id) => b.invoke_kasusHapus(id),
  cadangkan: async (sandi) => new Uint8Array(await b.invoke_kasusCadangkan(sandi)),
  pulihkan: (berkas, sandi) => b.invoke_kasusPulihkan([...berkas], sandi)
};
