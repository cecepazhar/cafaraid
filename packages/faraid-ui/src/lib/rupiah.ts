/** Same limit as the engine: every amount stays an exact JavaScript integer. */
export const RUPIAH_MAKS = Number.MAX_SAFE_INTEGER;

const SATUAN: Record<string, bigint> = {
  ribu: 1_000n, rb: 1_000n, k: 1_000n,
  juta: 1_000_000n, jt: 1_000_000n,
  miliar: 1_000_000_000n, milyar: 1_000_000_000n, m: 1_000_000_000n,
  triliun: 1_000_000_000_000n, t: 1_000_000_000_000n
};

const pemisah = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 0 });

export function angka(n: number): string {
  return pemisah.format(n);
}

export function rupiah(n: number): string {
  return `Rp${angka(n)}`;
}

/**
 * Reads "250 juta", "1,5 miliar", "Rp 1.250.000". Returns `null` when the text is not a whole
 * rupiah amount within the limit; it never rounds.
 */
export function bacaRupiah(teks: string): number | null {
  const bersih = teks.trim().toLowerCase().replace(/^rp\.?\s*/, '').replace(/,-$/, '');
  const cocok = /^([\d.,]+)\s*([a-z]+)?$/.exec(bersih);
  if (!cocok) return null;
  const mentah = cocok[1]!;
  let skala = 1n;
  if (cocok[2]) {
    const s = SATUAN[cocok[2]];
    if (!s) return null;
    skala = s;
  }
  let bulat: string;
  let pecahan = '';
  const ribuan = /^\d{1,3}(\.\d{3})+(,\d+)?$/;
  if (ribuan.test(mentah)) {
    const [a, b = ''] = mentah.split(',');
    bulat = a!.replaceAll('.', '');
    pecahan = b;
  } else if (/^\d+$/.test(mentah)) {
    bulat = mentah;
  } else if (/^\d+,\d+$/.test(mentah) || (skala > 1n && /^\d+\.\d+$/.test(mentah))) {
    [bulat, pecahan] = mentah.split(/[.,]/) as [string, string];
  } else {
    return null;
  }
  const pembagi = 10n ** BigInt(pecahan.length);
  const total = BigInt(bulat + pecahan) * skala;
  if (total % pembagi !== 0n) return null;
  const hasil = total / pembagi;
  return hasil > BigInt(RUPIAH_MAKS) ? null : Number(hasil);
}

const KATA = ['', 'satu', 'dua', 'tiga', 'empat', 'lima', 'enam', 'tujuh', 'delapan', 'sembilan', 'sepuluh', 'sebelas'];

function ratusan(n: number): string {
  if (n < 12) return KATA[n]!;
  if (n < 20) return `${KATA[n - 10]} belas`;
  if (n < 100) return `${KATA[Math.floor(n / 10)]} puluh ${KATA[n % 10]}`.trim();
  const depan = n < 200 ? 'seratus' : `${KATA[Math.floor(n / 100)]} ratus`;
  return `${depan} ${ratusan(n % 100)}`.trim();
}

/** "dua ratus lima puluh juta rupiah" */
export function terbilang(n: number): string {
  if (n === 0) return 'nol rupiah';
  const nama = ['', 'ribu', 'juta', 'miliar', 'triliun', 'kuadriliun'];
  const bagian: string[] = [];
  let sisa = n;
  for (let i = 0; sisa > 0; i++) {
    const g = sisa % 1000;
    if (g) bagian.unshift(i === 1 && g === 1 ? 'seribu' : `${ratusan(g)} ${nama[i]}`.trim());
    sisa = Math.floor(sisa / 1000);
  }
  return `${bagian.join(' ')} rupiah`;
}
