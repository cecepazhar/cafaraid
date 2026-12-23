import type {
  ButirRencana, Hasil, IdTanya, Kasus, KasusTersimpan, Paket, Penjelasan, Perbandingan, Profil, RingkasanHarta, SiapAi, Tanya, TerisiCerita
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
  /** Paid documents, made on this device. The host checks the plan again before making one. */
  dokumen?: {
    paket(): Promise<Paket>;
    /** Reads the case from storage, so it is always saved first. */
    laporan(id: string): Promise<Uint8Array>;
    catatan(id: string): Promise<Uint8Array>;
    /** Price text such as "Rp1". Empty when no price was configured. */
    harga: string;
    /** Opens the plan screen. */
    bukaPaket(): void;
  };
  /** AI help. Nothing is sent before the user has seen the exact text and agreed. */
  ai?: {
    /** `kurang` says what is still missing, in a sentence for the user. */
    status(): Promise<{ dewasa: boolean; kurang: string | null }>;
    nyatakanDewasa(): Promise<void>;
    bukaPengaturan(): void;
    siapkanJelaskan(kasus: Kasus): Promise<SiapAi>;
    /** `kunci` stays the same when the user retries, so one request is never paid twice. */
    jelaskan(kasus: Kasus, teks: string, kunci: string): Promise<Penjelasan>;
    siapkanCerita(cerita: string, nama: string[]): Promise<SiapAi>;
    cerita(teks: string, kunci: string): Promise<TerisiCerita>;
  };
}

/** Hands a file made on this device to the user. */
export function unduh(isi: Uint8Array, nama: string, jenis: string) {
  const url = URL.createObjectURL(new Blob([isi as BlobPart], { type: jenis }));
  const a = document.createElement('a');
  a.href = url;
  a.download = nama;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 10_000);
}

/** Turns any thrown value into a sentence for the user. */
export function pesanGalat(e: unknown): string {
  if (e instanceof Error) return e.message;
  if (typeof e === 'string') return e;
  if (e && typeof e === 'object' && 'message' in e) return String((e as { message: unknown }).message);
  return 'Terjadi kesalahan yang tidak dikenal.';
}
