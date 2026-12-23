import { expect, type Page } from '@playwright/test';

export const NAMA = 'Zulkarnain';
export const layar = (h: Page) => h.locator('[data-layar]').first().getAttribute('data-layar');
export const tunggu = (h: Page, id: string) => expect(h.locator(`[data-layar="${id}"]`)).toBeVisible();
export const klik = (h: Page, nama: string | RegExp) => h.getByRole('button', { name: nama, exact: typeof nama === 'string' }).click();
export const lanjut = (h: Page) => klik(h, 'Lanjut');

/** Wife, mother, one son, one daughter, with an estate. One entry per question, in order. */
export const CONTOH: [string, (h: Page) => Promise<unknown>][] = [
  ['A1', async (h) => { await h.getByLabel('Laki-laki', { exact: true }).check(); await h.getByLabel(/Nama panggilan/).fill(NAMA); }],
  ['A2', (h) => h.getByLabel('Ya', { exact: true }).check()],
  ['A3', (h) => h.getByLabel('Tanggal wafat').fill('2026-01-15')],
  ['B1', (h) => h.getByLabel('Ya, istri masih hidup').check()],
  ['B2', async (h) => {
    await h.getByRole('group', { name: 'Ayah' }).getByLabel('Sudah wafat').check();
    await h.getByRole('group', { name: 'Ibu' }).getByLabel('Masih hidup').check();
  }],
  ['B3', async (h) => { await klik(h, 'Tambah Anak laki-laki'); await klik(h, 'Tambah Anak perempuan'); }],
  ['B4', async () => {}],
  ['B6', (h) => h.getByLabel('Sudah wafat').check()],
  ['B8', (h) => h.getByLabel('Tidak ada', { exact: true }).check()],
  ['C1', (h) => h.getByLabel('Rumah', { exact: true }).fill('300 juta')],
  ['C2', (h) => h.getByLabel('Nilai seluruh harta bersama').fill('600000000')],
  ['C3', async () => {}],
  ['C4', async () => {}],
  ['D1', (h) => h.getByLabel('Biaya pemakaman').fill('10 juta')],
  ['D2', async (h) => { await klik(h, '+ Tambah hutang'); await h.getByLabel('Hutang kepada').fill('Bank Uji'); await h.getByLabel('Jumlah hutang').fill('90 juta'); }],
  ['D3', async () => {}]
];

/** Walks the example from the opening to the result; `tiap` runs on every screen once it is filled. */
export async function jalani(h: Page, tiap: (id: string) => Promise<unknown> = async () => {}) {
  await h.goto('/');
  await tunggu(h, 'sambutan');
  await tiap('sambutan');
  await klik(h, 'Mulai');
  for (const [id, isi] of CONTOH) {
    await tunggu(h, id);
    await isi(h);
    await tiap(id);
    await lanjut(h);
  }
  await tunggu(h, 'periksa');
  await tiap('periksa');
  await klik(h, 'Hitung pembagian');
  await tunggu(h, 'proses');
  await tiap('proses');
  await klik(h, 'Lihat hasil');
  await tunggu(h, 'hasil');
  await tiap('hasil');
}
