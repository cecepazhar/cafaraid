import { NAMA_KODE, URUTAN_KODE, jumlah, sebutan } from './jawaban';
import type { IdTanya, Kasus, Kode } from './jenis';
import { rupiah } from './rupiah';

export function judul(q: IdTanya, k: Kasus): string {
  const s = sebutan(k);
  const pasangan = k.pewaris.jenis === 'perempuan' ? 'suami' : 'istri';
  const teks: Record<IdTanya, string> = {
    A1: 'Siapa yang wafat?',
    A2: `Apakah ${s} beragama Islam?`,
    A3: `Kapan ${s} wafat?`,
    B1: `Apakah ${pasangan} ${s} masih hidup?`,
    B2: `Apakah ayah dan ibu ${s} masih hidup?`,
    B3: `Berapa anak ${s} yang masih hidup?`,
    B4: `Adakah anak ${s} yang wafat lebih dulu dan meninggalkan anak?`,
    B5: `Berapa saudara ${s} yang masih hidup?`,
    B6: `Apakah kakek atau nenek ${s} masih hidup?`,
    B7: `Kerabat laki-laki dari pihak ayah ${s}`,
    B8: 'Adakah keadaan khusus?',
    C1: `Harta atas nama ${s} sendiri`,
    C2: `Harta yang diperoleh ${s} bersama ${pasangan}`,
    C3: `Barang titipan atau pinjaman yang ada pada ${s}`,
    C4: `Uang ${s} yang masih dipinjam orang lain`,
    D1: 'Biaya pengobatan terakhir dan pemakaman',
    D2: `Adakah hutang ${s}?`,
    D3: `Apakah ${s} berwasiat?`
  };
  return teks[q];
}

const orang = (k: Kasus, kode: Kode[]) =>
  kode.filter((x) => jumlah(k, x) > 0).map((x) => `${NAMA_KODE[x]}: ${jumlah(k, x)}`).join(', ') || 'Tidak ada';
const tanggal = (t: string) =>
  new Date(`${t}T00:00:00Z`).toLocaleDateString('id-ID', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' });
const uang = (n: number) => (n > 0 ? rupiah(n) : 'Tidak ada');
const total = (a: number[]) => a.reduce((x, y) => x + y, 0);

/** One line for the review screen: what the user answered, not a calculation of shares. */
export function ringkas(q: IdTanya, k: Kasus): string {
  if (k.belum_tahu.includes(q)) return 'Belum tahu';
  const h = k.harta;
  switch (q) {
    case 'A1': return `${k.pewaris.jenis === 'perempuan' ? 'Perempuan' : 'Laki-laki'}${k.pewaris.nama.trim() ? `, ${k.pewaris.nama.trim()}` : ''}`;
    case 'A2': return k.pewaris.muslim ? 'Ya' : 'Tidak';
    case 'A3': return k.pewaris.tanggal_wafat ? tanggal(k.pewaris.tanggal_wafat) : 'Belum tahu';
    case 'B1': return orang(k, ['H', 'W']);
    case 'B2': return orang(k, ['F', 'M']);
    case 'B3': return orang(k, ['S', 'D']);
    case 'B4': {
      const n = k.kerabat_lain.cucu_dari_anak_perempuan;
      const o = orang(k, ['SS', 'SD']);
      return n ? `${o === 'Tidak ada' ? '' : `${o}, `}Cucu dari anak perempuan: ${n}` : o;
    }
    case 'B5': return orang(k, ['FB', 'FS', 'CB', 'CS', 'U']);
    case 'B6': return orang(k, ['GF', 'GMm', 'GMp']);
    case 'B7': return orang(k, ['NB', 'NA', 'PB', 'PA', 'QB', 'QA']);
    case 'B8': {
      const { cucu_dari_anak_perempuan: _, ...lain } = k.kerabat_lain;
      const n =
        [...Object.values(k.keadaan), ...Object.values(lain)].filter(Boolean).length +
        URUTAN_KODE.filter((x) => k.dikeluarkan.some((d) => d.kode === x)).length;
      return n ? `${n} keadaan dicatat` : 'Tidak ada';
    }
    case 'C1': return h.tanpa_nilai ? 'Belum tahu nilainya' : uang(total(h.pribadi.map((a) => a.nilai)));
    case 'C2': return uang(total(h.bersama));
    case 'C3': return uang(h.titipan);
    case 'C4': return `Kembali: ${uang(h.piutang_tertagih)}. Ragu: ${uang(h.piutang_ragu)}`;
    case 'D1': return uang(h.biaya_sakit + h.biaya_jenazah);
    case 'D2': return uang(total(h.hutang.map((x) => x.jumlah)));
    case 'D3': return uang(total(h.wasiat.map((x) => x.jumlah)));
  }
}
