import type { KasusTersimpan, Penyimpanan } from '$faraid';

/** The backup functions of crates/faraid-wasm. */
export interface Cadangan {
  enkripsi_cadangan(cadangan: string, sandi: string, acak: Uint8Array): Uint8Array;
  dekripsi_cadangan(berkas: Uint8Array, sandi: string): string;
}

interface Rekaman {
  id: string;
  iv: Uint8Array<ArrayBuffer>;
  isi: ArrayBuffer;
}

const janji = <T>(r: IDBRequest<T>) =>
  new Promise<T>((ya, tidak) => {
    r.onsuccess = () => ya(r.result);
    r.onerror = () => tidak(r.error);
  });
const selesai = (t: IDBTransaction) =>
  new Promise<void>((ya, tidak) => {
    t.oncomplete = () => ya();
    t.onerror = t.onabort = () => tidak(t.error ?? new Error('Penyimpanan browser menolak perubahan.'));
  });

/**
 * Cases in IndexedDB, each one encrypted with AES-256-GCM. The key is created in this browser and
 * cannot be exported by scripts. It protects copied database files, not someone using this browser.
 */
export function simpananWeb(cadangan: Cadangan, batas: number): Penyimpanan {
  let terbuka: Promise<{ db: IDBDatabase; kunci: CryptoKey }> | null = null;

  async function siapkan() {
    const r = indexedDB.open('cafaraid', 1);
    r.onupgradeneeded = () => {
      r.result.createObjectStore('kasus', { keyPath: 'id' });
      r.result.createObjectStore('kunci');
    };
    const db = await janji(r);
    db.onversionchange = () => db.close();
    const calon = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
    // One transaction, so two tabs opened together agree on a single key.
    const t = db.transaction('kunci', 'readwrite');
    const lama = (await janji(t.objectStore('kunci').get('utama'))) as CryptoKey | undefined;
    if (!lama) t.objectStore('kunci').put(calon, 'utama');
    await selesai(t);
    // Asks the browser not to evict the data by itself. It may refuse.
    void navigator.storage?.persist?.().catch(() => false);
    return { db, kunci: lama ?? calon };
  }
  const buka = () =>
    (terbuka ??= siapkan().catch((e) => {
      terbuka = null;
      throw e;
    }));

  // The id is authenticated, so records cannot be swapped with each other.
  const cara = (id: string, iv: Uint8Array<ArrayBuffer>) => ({ name: 'AES-GCM', iv, additionalData: new TextEncoder().encode(id) });

  async function kunciRapat(k: KasusTersimpan): Promise<Rekaman> {
    const { kunci } = await buka();
    const iv = crypto.getRandomValues(new Uint8Array(12));
    return { id: k.id, iv, isi: await crypto.subtle.encrypt(cara(k.id, iv), kunci, new TextEncoder().encode(JSON.stringify(k))) };
  }

  async function daftar(): Promise<KasusTersimpan[]> {
    const { db, kunci } = await buka();
    const semua = (await janji(db.transaction('kasus').objectStore('kasus').getAll())) as Rekaman[];
    return Promise.all(
      semua.map(async (r) => JSON.parse(new TextDecoder().decode(await crypto.subtle.decrypt(cara(r.id, r.iv), kunci, r.isi))))
    );
  }

  return {
    daftar,
    async simpan(k) {
      const { db } = await buka();
      const r = await kunciRapat(k);
      const t = db.transaction('kasus', 'readwrite');
      const s = t.objectStore('kasus');
      const [ada, jumlah] = await Promise.all([janji(s.getKey(k.id)), janji(s.count())]);
      // Only a new case can hit the limit. Existing cases stay editable.
      if (ada === undefined && jumlah >= batas) {
        t.abort();
        throw new Error(`Versi gratis menyimpan sampai ${batas} kasus. Hapus satu kasus untuk menyimpan yang baru.`);
      }
      s.put(r);
      await selesai(t);
    },
    async hapus(id) {
      const { db } = await buka();
      const t = db.transaction('kasus', 'readwrite');
      t.objectStore('kasus').delete(id);
      await selesai(t);
    },
    async cadangkan(sandi) {
      const isi = { dibuat: new Date().toISOString(), versi_aplikasi: 'web', kasus: await daftar() };
      return cadangan.enkripsi_cadangan(JSON.stringify(isi), sandi, crypto.getRandomValues(new Uint8Array(40)));
    },
    async pulihkan(berkas, sandi) {
      const { kasus } = JSON.parse(cadangan.dekripsi_cadangan(berkas, sandi)) as { kasus: KasusTersimpan[] };
      const rekaman = await Promise.all(kasus.map(kunciRapat));
      const { db } = await buka();
      const t = db.transaction('kasus', 'readwrite');
      for (const r of rekaman) t.objectStore('kasus').put(r);
      await selesai(t);
      return kasus.length;
    }
  };
}
