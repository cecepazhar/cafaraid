import type { KasusTersimpan, Layanan, MesinFaraid, Paket, Penyimpanan } from '$faraid';
import * as b from '$lib/api/generated_bindings';
import { panggil } from './galat';

const j = JSON.stringify;
const urai = async (teks: Promise<string>) => JSON.parse(await panggil(teks));

/** The native engine. Every answer is parsed as is, nothing is computed here. */
export const mesinTauri: MesinFaraid = {
  menampilkanDraf: () => panggil(b.invoke_faraidMenampilkanDraf()),
  kasusBaru: () => urai(b.invoke_faraidKasusBaru()),
  hitung: (k, p) => urai(b.invoke_faraidHitung(j(k), p)),
  bandingkan: (k) => urai(b.invoke_faraidBandingkan(j(k))),
  pertanyaanBerikutnya: (k) => urai(b.invoke_faraidPertanyaanBerikutnya(j(k))),
  pertanyaan: (k, id) => urai(b.invoke_faraidPertanyaan(j(k), id)),
  rencana: (k) => urai(b.invoke_faraidRencana(j(k))),
  ringkasanHarta: (k, p) => urai(b.invoke_faraidRingkasanHarta(j(k), p))
};

/** Cases in the encrypted SQLCipher database. */
export const simpananTauri: Penyimpanan = {
  daftar: () => panggil(b.invoke_kasusDaftar()) as Promise<KasusTersimpan[]>,
  simpan: (k) =>
    panggil(b.invoke_kasusSimpan(k), {
      'FRD-PRO-001': 'Batas kasus versi gratis sudah tercapai. Hapus satu kasus, atau pakai Paket Keluarga untuk menyimpan tanpa batas.'
    }),
  hapus: (id) => panggil(b.invoke_kasusHapus(id)),
  cadangkan: async (sandi) => new Uint8Array(await panggil(b.invoke_kasusCadangkan(sandi))),
  pulihkan: (berkas, sandi) => panggil(b.invoke_kasusPulihkan([...berkas], sandi))
};

export interface StatusPaket {
  paket: Paket;
  peringatan: 'masa_tenggang' | 'berakhir' | 'perlu_daring' | null;
  berlakuSampai: string | null;
  email: string | null;
  layananAda: boolean;
  batasKasusGratis: number;
}
export const statusPaket = (): Promise<StatusPaket> => panggil(b.invoke_paketStatus());
export const segarkanPaket = (): Promise<StatusPaket> => panggil(b.invoke_paketSegarkan());

/** Prices come from the build configuration and are never written in this repository. */
export const HARGA = {
  keluarga: (import.meta.env.VITE_HARGA_KELUARGA as string | undefined) ?? '',
  profesional: (import.meta.env.VITE_HARGA_PROFESIONAL as string | undefined) ?? ''
};

export const layananDokumen = (bukaPaket: () => void): NonNullable<Layanan['dokumen']> => ({
  paket: async () => (await statusPaket()).paket,
  laporan: async (id) => new Uint8Array(await panggil(b.invoke_dokumenLaporan(id))),
  catatan: async (id) => new Uint8Array(await panggil(b.invoke_dokumenCatatan(id))),
  harga: HARGA.keluarga,
  bukaPaket
});

export type SumberAi = 'gateway' | 'byok' | 'lokal';
export interface PengaturanAi {
  sumber: SumberAi | null;
  dewasa: boolean;
  byok: { alamat: string; model: string };
  lokal: { alamat: string; model: string };
}
export interface StatusAi {
  pengaturan: PengaturanAi;
  gateway_ada: boolean;
  kunci_ada: boolean;
  kurang: string | null;
}
export const statusAi = (): Promise<StatusAi> => panggil(b.invoke_bantuanAiStatus());
/** `kunci`: null keeps the stored key, an empty text removes it. */
export const aturAi = (p: PengaturanAi, kunci: string | null): Promise<StatusAi> => panggil(b.invoke_bantuanAiAtur(p, kunci));

export const layananAi = (bukaPengaturan: () => void): NonNullable<Layanan['ai']> => ({
  status: async () => {
    const s = await statusAi();
    return { dewasa: s.pengaturan.dewasa, kurang: s.kurang };
  },
  nyatakanDewasa: async () => void (await aturAi({ ...(await statusAi()).pengaturan, dewasa: true }, null)),
  bukaPengaturan,
  siapkanJelaskan: (k) => panggil(b.invoke_bantuanAiSiapkanJelaskan(k)),
  jelaskan: (k, teks, kunci) => panggil(b.invoke_bantuanAiJelaskan(k, teks, kunci)),
  siapkanCerita: (cerita, nama) => panggil(b.invoke_bantuanAiSiapkanCerita(cerita, nama)),
  cerita: (teks, kunci) => panggil(b.invoke_bantuanAiCerita(teks, kunci))
});

export interface Lembaga {
  nama: string;
  logo: number[] | null;
}
export const bacaLembaga = (): Promise<Lembaga | null> => panggil(b.invoke_lembagaBaca());
export const simpanLembaga = (l: Lembaga | null): Promise<void> => panggil(b.invoke_lembagaSimpan(l));

/** Any picture becomes a small JPEG on white, the one format the report embeds. */
export async function logoJpeg(berkas: File): Promise<number[]> {
  const gambar = await createImageBitmap(berkas).catch(() => {
    throw new Error('Gambar tidak bisa dibaca. Pakai berkas PNG atau JPG.');
  });
  const skala = Math.min(1, 800 / gambar.width, 400 / gambar.height);
  const kanvas = document.createElement('canvas');
  kanvas.width = Math.max(1, Math.round(gambar.width * skala));
  kanvas.height = Math.max(1, Math.round(gambar.height * skala));
  const c = kanvas.getContext('2d')!;
  c.fillStyle = '#fff';
  c.fillRect(0, 0, kanvas.width, kanvas.height);
  c.drawImage(gambar, 0, 0, kanvas.width, kanvas.height);
  const blob = await new Promise<Blob | null>((ok) => kanvas.toBlob(ok, 'image/jpeg', 0.9));
  if (!blob) throw new Error('Gambar tidak bisa diolah di perangkat ini.');
  return [...new Uint8Array(await blob.arrayBuffer())];
}
