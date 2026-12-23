// Pure changes to a case. Nothing here computes a share.
import type { Dikeluarkan, IdTanya, Kasus, KasusTersimpan, Kode, Sebab } from './jenis';

export const NAMA_KODE: Record<Kode, string> = {
  H: 'Suami', W: 'Istri', S: 'Anak laki-laki', D: 'Anak perempuan',
  SS: 'Cucu laki-laki dari anak laki-laki', SD: 'Cucu perempuan dari anak laki-laki',
  F: 'Ayah', M: 'Ibu', GF: 'Kakek dari ayah', GMm: 'Nenek dari ibu', GMp: 'Nenek dari ayah',
  FB: 'Saudara laki-laki kandung', FS: 'Saudara perempuan kandung',
  CB: 'Saudara laki-laki seayah', CS: 'Saudara perempuan seayah', U: 'Saudara seibu',
  NB: 'Anak laki-laki dari saudara laki-laki kandung', NA: 'Anak laki-laki dari saudara laki-laki seayah',
  PB: 'Paman kandung dari pihak ayah', PA: 'Paman seayah dari pihak ayah',
  QB: 'Anak laki-laki dari paman kandung', QA: 'Anak laki-laki dari paman seayah'
};
export const URUTAN_KODE = Object.keys(NAMA_KODE) as Kode[];

const KERABAT_AYAH: Kode[] = ['NB', 'NA', 'PB', 'PA', 'QB', 'QA'];

export const jumlah = (k: Kasus, kode: Kode): number => k.ahli[kode] ?? 0;

/** Sets a count and trims exclusions that would exceed it. A stored 0 means "answered: none". */
export function aturJumlah(k: Kasus, kode: Kode, n: number): void {
  k.ahli[kode] = n;
  let sisa = n;
  k.dikeluarkan = k.dikeluarkan.flatMap((d) => {
    if (d.kode !== kode) return [d];
    const ambil = Math.min(d.jumlah, sisa);
    sisa -= ambil;
    return ambil > 0 ? [{ ...d, jumlah: ambil }] : [];
  });
  if (kode === 'H' || kode === 'W') k.harta.bersama = k.harta.bersama.slice(0, n);
  if (n > 0 && KERABAT_AYAH.includes(kode)) k.kerabat_lain.laki_laki_pihak_ayah = false;
}

function lupakan(k: Kasus, kode: Kode): void {
  aturJumlah(k, kode, 0);
  delete k.ahli[kode];
}

export function aturJenis(k: Kasus, jenis: 'laki_laki' | 'perempuan'): void {
  if (k.pewaris.jenis === jenis) return;
  k.pewaris.jenis = jenis;
  lupakan(k, 'H');
  lupakan(k, 'W');
  k.dijawab = k.dijawab.filter((q) => q !== 'B1' && q !== 'C2');
}

/** People left out for one kind of reason, per code. */
export function jumlahKeluar(k: Kasus, kode: Kode, jenis: Sebab['jenis']): number {
  return k.dikeluarkan.filter((d) => d.kode === kode && d.sebab.jenis === jenis).reduce((a, d) => a + d.jumlah, 0);
}

export function aturKeluar(k: Kasus, kode: Kode, sebab: Sebab, n: number): void {
  const lain: Dikeluarkan[] = k.dikeluarkan.filter((d) => !(d.kode === kode && d.sebab.jenis === sebab.jenis));
  k.dikeluarkan = n > 0 ? [...lain, { kode, jumlah: n, sebab }] : lain;
}

export function hapusSebab(k: Kasus, jenis: Sebab['jenis']): void {
  k.dikeluarkan = k.dikeluarkan.filter((d) => d.sebab.jenis !== jenis);
}

/** Resets the fields of one screen, used by "Belum tahu". */
export function kosongkan(k: Kasus, q: IdTanya): void {
  const kode: Partial<Record<IdTanya, Kode[]>> = {
    B1: ['H', 'W'], B2: ['F', 'M'], B3: ['S', 'D'], B4: ['SS', 'SD'],
    B5: ['FB', 'FS', 'CB', 'CS', 'U'], B6: ['GF', 'GMm', 'GMp'], B7: KERABAT_AYAH
  };
  for (const x of kode[q] ?? []) lupakan(k, x);
  const h = k.harta;
  switch (q) {
    case 'A3': k.pewaris.tanggal_wafat = null; break;
    case 'B4': k.kerabat_lain.cucu_dari_anak_perempuan = 0; break;
    case 'B7': k.kerabat_lain.kerabat_jauh = false; k.kerabat_lain.laki_laki_pihak_ayah = false; break;
    case 'B8': kosongkanKeadaan(k); break;
    case 'C1': h.pribadi = []; break;
    case 'C2': h.bersama = []; break;
    case 'C3': h.titipan = 0; break;
    case 'C4': h.piutang_tertagih = 0; h.piutang_ragu = 0; break;
    case 'D1': h.biaya_sakit = 0; h.biaya_jenazah = 0; break;
    case 'D2': h.hutang = []; break;
    case 'D3': h.wasiat = []; h.semua_setuju = false; break;
  }
}

export function kosongkanKeadaan(k: Kasus): void {
  for (const x of Object.keys(k.keadaan) as (keyof typeof k.keadaan)[]) k.keadaan[x] = false;
  k.kerabat_lain.cicit = false;
  k.kerabat_lain.buyut = false;
  hapusSebab(k, 'bukan_muslim');
  hapusSebab(k, 'perbuatan');
  if (!k.dijawab.includes('B7')) {
    k.kerabat_lain.kerabat_jauh = false;
    k.kerabat_lain.laki_laki_pihak_ayah = false;
  }
}

export function tandai(k: Kasus, q: IdTanya, belumTahu: boolean): void {
  if (!k.dijawab.includes(q)) k.dijawab = [...k.dijawab, q].sort();
  k.belum_tahu = k.belum_tahu.filter((x) => x !== q);
  if (belumTahu) k.belum_tahu = [...k.belum_tahu, q].sort();
}

export function sebutan(k: Kasus): string {
  return k.pewaris.nama.trim() || (k.pewaris.jenis === 'perempuan' ? 'almarhumah' : 'almarhum');
}

const awalBesar = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

export function namaKasus(k: Kasus): string {
  const nama = k.pewaris.nama.trim();
  return nama ? `Warisan ${nama}` : awalBesar(k.pewaris.jenis ? `warisan ${sebutan(k)}` : 'kasus baru');
}

export function kasusTersimpanBaru(kasus: Kasus, kursor = 'A1'): KasusTersimpan {
  const kini = new Date().toISOString();
  return { id: crypto.randomUUID(), nama: namaKasus(kasus), dibuat: kini, diubah: kini, kursor, proses_dilihat: false, kasus };
}

/** "Lihat contoh": husband died, leaving a wife, a mother, one son and one daughter. */
export function isiContoh(k: Kasus): void {
  k.pewaris = { nama: 'Bapak Contoh', jenis: 'laki_laki', muslim: true, tanggal_wafat: null };
  k.ahli = { W: 1, F: 0, M: 1, S: 1, D: 1 };
  k.harta.pribadi = [{ jenis: 'rumah', nilai: 400_000_000 }];
  k.harta.bersama = [400_000_000];
  k.harta.biaya_jenazah = 10_000_000;
  k.harta.hutang = [{ kepada: 'Bank', jumlah: 90_000_000 }];
  k.dijawab = ['A1', 'A2', 'A3', 'B1', 'B2', 'B3', 'B4', 'B6', 'B8', 'C1', 'C2', 'C3', 'C4', 'D1', 'D2', 'D3'];
  k.belum_tahu = ['A3'];
}
