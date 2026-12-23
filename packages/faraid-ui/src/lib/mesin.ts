import type {
  ButirRencana, Hasil, IdTanya, Kasus, KasusTersimpan, Perbandingan, Profil, RingkasanHarta, Tanya
} from './jenis';

/** The engine. Both adapters return exactly what the Rust engine produced. */
export interface MesinFaraid {
  menampilkanDraf(): Promise<boolean>;
  kasusBaru(): Promise<Kasus>;
  hitung(kasus: Kasus, profil: Profil): Promise<Hasil>;
  bandingkan(kasus: Kasus): Promise<Perbandingan>;
  pertanyaanBerikutnya(kasus: Kasus): Promise<Tanya | null>;
  pertanyaan(kasus: Kasus, id: IdTanya): Promise<Tanya>;
  rencana(kasus: Kasus): Promise<ButirRencana[]>;
  ringkasanHarta(kasus: Kasus, profil: Profil): Promise<RingkasanHarta | null>;
}

/** Case storage: SQLCipher in the app, encrypted IndexedDB on the web. */
export interface Penyimpanan {
  daftar(): Promise<KasusTersimpan[]>;
  simpan(kasus: KasusTersimpan): Promise<void>;
  hapus(id: string): Promise<void>;
  /** Encrypted `.cafaraid` file holding every case. */
  cadangkan(sandi: string): Promise<Uint8Array>;
  /** Restores everything or nothing. Returns how many cases were written. */
  pulihkan(berkas: Uint8Array, sandi: string): Promise<number>;
}

/** Optional features of the host. A missing entry hides its button. */
export interface Layanan {
  laporanPdf?: (kasus: KasusTersimpan) => Promise<void> | void;
  catatan?: (kasus: KasusTersimpan) => Promise<void> | void;
  jelaskan?: (kasus: KasusTersimpan) => Promise<void> | void;
  ceritakan?: () => Promise<void> | void;
}

/** Turns any thrown value into a sentence for the user. */
export function pesanGalat(e: unknown): string {
  if (e instanceof Error) return e.message;
  if (typeof e === 'string') return e;
  if (e && typeof e === 'object' && 'message' in e) return String((e as { message: unknown }).message);
  return 'Terjadi kesalahan yang tidak dikenal.';
}
