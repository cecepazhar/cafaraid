import { expect, it } from 'vitest';
import { aturJenis, aturJumlah, aturKeluar, isiContoh, jumlahKeluar, kosongkan, namaKasus, tandai } from '../src/lib/jawaban';
import { mesin } from './mesin-uji';

it('mengurangi orang ikut memangkas pengecualian', async () => {
  const k = await mesin.kasusBaru();
  aturJumlah(k, 'S', 3);
  aturKeluar(k, 'S', { jenis: 'bukan_muslim' }, 2);
  aturKeluar(k, 'S', { jenis: 'wafat_lebih_dulu' }, 1);
  aturJumlah(k, 'S', 2);
  expect(k.dikeluarkan.reduce((a, d) => a + d.jumlah, 0)).toBe(2);
  aturJumlah(k, 'S', 0);
  expect(k.dikeluarkan).toEqual([]);
});

it('mengganti jenis kelamin almarhum membuang pasangan dan harta bersama', async () => {
  const k = await mesin.kasusBaru();
  isiContoh(k);
  aturJenis(k, 'perempuan');
  expect(k.ahli.W).toBeUndefined();
  expect(k.harta.bersama).toEqual([]);
  expect(k.dijawab).not.toContain('B1');
});

it('belum tahu mengosongkan isian dan mencatatnya', async () => {
  const k = await mesin.kasusBaru();
  aturJumlah(k, 'FB', 2);
  kosongkan(k, 'B5');
  tandai(k, 'B5', true);
  expect(k.ahli.FB).toBeUndefined();
  expect(k.belum_tahu).toEqual(['B5']);
  tandai(k, 'B5', false);
  expect(k.belum_tahu).toEqual([]);
  expect(jumlahKeluar(k, 'FB', 'bukan_muslim')).toBe(0);
});

it('contoh diterima engine dan semua pertanyaannya terjawab', async () => {
  const k = await mesin.kasusBaru();
  expect(namaKasus(k)).toBe('Kasus baru');
  isiContoh(k);
  expect(await mesin.pertanyaanBerikutnya(k)).toBeNull();
  const h = await mesin.hitung(k, 'khi');
  if (h.status !== 'Final') throw new Error(h.status);
  expect(h.pembagian.harta?.warisan_bersih).toBe(500_000_000);
  expect(h.pembagian.penerima.map((p) => [p.kode, p.pecahan_kelompok])).toEqual(
    expect.arrayContaining([['W', '1/8'], ['M', '1/6'], ['S', '17/36'], ['D', '17/72']])
  );
});

it('setiap bentuk isian dari UI dikenali engine', async () => {
  const k = await mesin.kasusBaru();
  isiContoh(k);
  aturKeluar(k, 'D', { jenis: 'perbuatan', perbuatan: 'pembunuhan_sengaja', putusan_tetap: true }, 1);
  k.harta.wasiat = [{ penerima: 'Masjid', jumlah: 5, ke_ahli_waris: false }];
  k.kerabat_lain.cucu_dari_anak_perempuan = 1;
  for (const p of ['khi', 'syafii', 'hanafi', 'maliki', 'hanbali'] as const) expect((await mesin.hitung(k, p)).status).toBeTruthy();
  expect((await mesin.bandingkan(k)).hasil).toHaveLength(5);
  expect((await mesin.rencana(k)).every((r) => typeof r.akibat === 'string')).toBe(true);
  expect((await mesin.ringkasanHarta(k, 'khi'))?.batas_wasiat).toBe(166_666_666);
});
