import type { KasusTersimpan } from '../src/lib/jenis';
import type { Penyimpanan } from '../src/lib/mesin';

export function simpananMemori(isi: Map<string, KasusTersimpan> = new Map()): Penyimpanan {
  return {
    daftar: async () => [...isi.values()].map((k) => structuredClone(k)),
    simpan: async (k) => void isi.set(k.id, structuredClone(k)),
    hapus: async (id) => void isi.delete(id),
    cadangkan: async () => new Uint8Array(),
    pulihkan: async () => 0
  };
}
