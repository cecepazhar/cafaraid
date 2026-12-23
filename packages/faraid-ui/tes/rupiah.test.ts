import { describe, expect, it } from 'vitest';
import { bacaRupiah, rupiah, RUPIAH_MAKS, terbilang } from '../src/lib/rupiah';

describe('bacaRupiah', () => {
  it.each([
    ['250 juta', 250_000_000],
    ['1,5 miliar', 1_500_000_000],
    ['1.5 miliar', 1_500_000_000],
    ['Rp 1.250.000', 1_250_000],
    ['Rp1.250.000,-', 1_250_000],
    ['1000', 1000],
    ['750rb', 750_000],
    ['2 triliun', 2_000_000_000_000],
    ['0', 0],
    [String(RUPIAH_MAKS), RUPIAH_MAKS]
  ])('%s', (teks, n) => expect(bacaRupiah(teks)).toBe(n));

  it.each(['', 'abc', '-5', '1.25', '1,5', '12.34.567', '3 ember', '0,0000001 juta', '9007199254740992', '1e9'])(
    'menolak %j',
    (teks) => expect(bacaRupiah(teks)).toBeNull()
  );
});

it('menulis rupiah dengan titik ribuan', () => expect(rupiah(1_250_000)).toBe('Rp1.250.000'));

it.each([
  [0, 'nol rupiah'],
  [11, 'sebelas rupiah'],
  [1000, 'seribu rupiah'],
  [1001, 'seribu satu rupiah'],
  [21_100, 'dua puluh satu ribu seratus rupiah'],
  [250_000_000, 'dua ratus lima puluh juta rupiah'],
  [1_000_000, 'satu juta rupiah'],
  [1_500_000_019, 'satu miliar lima ratus juta sembilan belas rupiah']
])('terbilang %d', (n, teks) => expect(terbilang(n)).toBe(teks));
