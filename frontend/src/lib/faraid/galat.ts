/** Backend errors arrive as `{ code, message }` with a technical prefix. Users get a sentence. */
const PESAN: Record<string, string> = {
  'FRD-PRO-001': 'Fitur ini memerlukan paket berbayar yang aktif.',
  'FRD-AUTH-003': 'Profil ini tidak punya izin untuk tindakan ini.',
  'FRD-VAULT-001': 'Aplikasi masih terkunci.',
  'FRD-DB-004': 'Kasus tidak ditemukan.',
  'FRD-HTTP-003': 'Server tidak menjawab. Coba lagi nanti.',
  'FRD-HTTP-007': 'Tidak bisa terhubung ke server. Periksa koneksi internet.'
};

export function kalimat(e: unknown, khusus: Record<string, string> = {}): string {
  if (!e || typeof e !== 'object') return String(e);
  const { code = '', message = '' } = e as { code?: string; message?: string };
  return khusus[code] ?? PESAN[code] ?? (message.replace(/^[a-z]+: /, '') || 'Terjadi kesalahan yang tidak dikenal.');
}

/** Runs a backend call and turns its failure into an `Error` with a readable message. */
export async function panggil<T>(janji: Promise<T>, khusus?: Record<string, string>): Promise<T> {
  try {
    return await janji;
  } catch (e) {
    throw new Error(kalimat(e, khusus));
  }
}
