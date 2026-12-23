// Mirrors crates/faraid-core/src/model.rs. The engine rejects unknown fields, and
// tes/kontrak.test.ts feeds these shapes through the real engine.

export type Profil = 'khi' | 'syafii' | 'hanafi' | 'maliki' | 'hanbali';
export type Kode =
  | 'H' | 'W' | 'S' | 'D' | 'SS' | 'SD' | 'F' | 'M' | 'GF' | 'GMm' | 'GMp'
  | 'FB' | 'FS' | 'CB' | 'CS' | 'U' | 'NB' | 'NA' | 'PB' | 'PA' | 'QB' | 'QA';
export type IdTanya =
  | 'A1' | 'A2' | 'A3' | 'B1' | 'B2' | 'B3' | 'B4' | 'B5' | 'B6' | 'B7' | 'B8'
  | 'C1' | 'C2' | 'C3' | 'C4' | 'D1' | 'D2' | 'D3';
export type JenisPerbuatan = 'pembunuhan_sengaja' | 'pembunuhan_tidak_sengaja' | 'lain';

export type Sebab =
  | { jenis: 'wafat_lebih_dulu' }
  | { jenis: 'bukan_muslim' }
  | { jenis: 'bercerai' }
  | { jenis: 'perbuatan'; perbuatan: JenisPerbuatan; putusan_tetap: boolean };

export interface Dikeluarkan {
  kode: Kode;
  jumlah: number;
  sebab: Sebab;
}

export interface Keadaan {
  janin: boolean;
  orang_hilang: boolean;
  wafat_bersamaan: boolean;
  ahli_waris_wafat_kemudian: boolean;
  khuntsa: boolean;
  masa_iddah: boolean;
  talak_saat_sakit: boolean;
  anak_luar_kawin: boolean;
  anak_angkat: boolean;
}

export interface KerabatLain {
  cucu_dari_anak_perempuan: number;
  cicit: boolean;
  buyut: boolean;
  kerabat_jauh: boolean;
  laki_laki_pihak_ayah: boolean;
}

export interface Harta {
  tanpa_nilai: boolean;
  pribadi: { jenis: string; nilai: number }[];
  bersama: number[];
  titipan: number;
  piutang_tertagih: number;
  piutang_ragu: number;
  biaya_sakit: number;
  biaya_jenazah: number;
  hutang: { kepada: string; jumlah: number }[];
  wasiat: { penerima: string; jumlah: number; ke_ahli_waris: boolean }[];
  semua_setuju: boolean;
  wasiat_wajibah: number;
  hibah_anak: number;
}

export interface Kasus {
  versi_skema: number;
  pewaris: {
    nama: string;
    jenis: 'laki_laki' | 'perempuan' | null;
    muslim: boolean | null;
    tanggal_wafat: string | null;
  };
  ahli: Partial<Record<Kode, number>>;
  dikeluarkan: Dikeluarkan[];
  kerabat_lain: KerabatLain;
  keadaan: Keadaan;
  harta: Harta;
  profil: Profil;
  dijawab: IdTanya[];
  belum_tahu: IdTanya[];
}

export interface Alasan {
  id_aturan: string;
  pesan: string;
}
export type Nilai = { jenis: 'rupiah'; nilai: number } | { jenis: 'pecahan'; nilai: string };

export interface Langkah {
  urutan: number;
  tahap: 'harta' | 'ahli_waris' | 'bagian';
  id_aturan: string;
  judul: string;
  kalimat: string;
  sebelum: Nilai | null;
  sesudah: Nilai | null;
}

export interface Penerima {
  kode: Kode;
  nama: string;
  jumlah: number;
  pecahan_kelompok: string;
  pecahan_per_orang: string;
  persen_kelompok: string;
  persen_per_orang: string;
  permil_kelompok: number;
  rupiah_per_orang: number | null;
  rupiah_kelompok: number | null;
  id_aturan: string[];
  alasan: string;
}

export interface Terhalang {
  kode: Kode;
  nama: string;
  jumlah: number;
  penghalang: Kode[];
  id_aturan: string;
  alasan: string;
}

export interface RingkasanHarta {
  peninggalan: number;
  selisih_harta_bersama: number;
  setelah_kewajiban: number;
  batas_wasiat: number;
  wasiat_dilaksanakan: number;
  rincian_wasiat: { penerima: string; diminta: number; dilaksanakan: number }[];
  sisa_pembulatan_wasiat: number;
  wasiat_wajibah: number;
  warisan_bersih: number;
}

export interface Pembagian {
  harta: RingkasanHarta | null;
  penerima: Penerima[];
  terhalang: Terhalang[];
  sisa_belum_ditentukan: string;
  sisa_pembulatan: number | null;
}

interface DasarHasil {
  versi_aturan: string;
  profil: Profil;
  status_review: 'draf' | 'disetujui';
  langkah: Langkah[];
  catatan: Alasan[];
}

export type Hasil = DasarHasil &
  (
    | { status: 'Final'; pembagian: Pembagian }
    | { status: 'Sementara'; pembagian: Pembagian; menunggu: Alasan[] }
    | { status: 'TidakDidukung'; alasan: Alasan[] }
    | { status: 'HartaTidakCukup'; peninggalan: number; kekurangan: number }
    | { status: 'InputSalah'; kesalahan: { kolom: string; pesan: string }[] }
  );

export interface Perbandingan {
  hasil: Hasil[];
  baris: { kode: Kode; nama: string; berbeda: boolean; sel: { profil: Profil; teks: string; berbeda: boolean }[] }[];
  penyebab: string[];
}

export interface Tanya {
  id: IdTanya;
  kolom: string[];
}

export interface ButirRencana {
  id: IdTanya;
  kelompok: 'almarhum' | 'keluarga' | 'harta' | 'kewajiban';
  perlu: boolean;
  dijawab: boolean;
  belum_tahu: boolean;
  /** What follows from "belum tahu". */
  akibat: string;
}

export const NAMA_PROFIL: Record<Profil, string> = {
  khi: 'KHI',
  syafii: "Syafi'i",
  hanafi: 'Hanafi',
  maliki: 'Maliki',
  hanbali: 'Hanbali'
};
export const PROFIL = Object.keys(NAMA_PROFIL) as Profil[];

/** What the family agreed on, one row per person. */
export interface BarisSepakat {
  kode: Kode;
  urut: number;
  nama: string;
  rupiah: number;
}
export interface Kesepakatan {
  baris: BarisSepakat[];
}
/** Exactly what will be sent to a model, shown before the user agrees. */
export interface SiapAi {
  teks: string;
  kepada: string;
  kredit_tertinggi: number | null;
  saldo: number | null;
  /** Mask labels with the original names. Never leaves the device. */
  nama: [string, string][];
}
export interface Penjelasan {
  ringkasan: string;
  penerima: { label: string; pecahan: string; penjelasan: string; aturan: string[] }[];
}
export interface TemuanCerita {
  kunci: string;
  label: string;
  /** Where the value goes, for example "ahli.W". */
  jalur: string;
  nilai: number | string | boolean;
  kutipan: string;
}
export interface TerisiCerita {
  isian: TemuanCerita[];
  belum_diketahui: string[];
}
export type Paket = 'gratis' | 'keluarga' | 'profesional';

/** One stored case. `kursor` is a question ID, `periksa`, `proses`, or `hasil`. */
export interface KasusTersimpan {
  id: string;
  nama: string;
  dibuat: string;
  diubah: string;
  kursor: string;
  proses_dilihat: boolean;
  kasus: Kasus;
  kesepakatan?: Kesepakatan;
}
