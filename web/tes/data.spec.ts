import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { NAMA, jalani, klik, tunggu } from './bantu';

const SANDI = 'sandi-uji-gerbang-2';
const JEJAK = ['../target/faraid/jejak/draf/jejak.exe', '../target/faraid/jejak/draf/jejak'].find((p) => existsSync(p));

test('tidak ada data kasus yang meninggalkan browser, dan situs jalan tanpa internet', async ({ page, context, baseURL }, info) => {
  const catatan: string[] = [];
  context.on('request', (r) => catatan.push(`${r.method()} ${r.url()} ${r.postData() ?? ''}`.trim()));
  page.on('websocket', (w) => catatan.push(`WS ${w.url()}`));
  await page.goto('/');
  await page.evaluate(() => navigator.serviceWorker.ready.then(() => true));
  await page.reload();
  await expect.poll(() => page.evaluate(() => navigator.serviceWorker.controller !== null)).toBe(true);

  await context.setOffline(true);
  const sebelumIsi = catatan.length;
  await jalani(page);
  await expect(page.locator('[data-layar="hasil"]')).toContainText('Rp236.111.111');
  await klik(page, 'Simpan');
  await tunggu(page, 'daftar');
  await context.setOffline(false);
  await page.reload();
  await tunggu(page, 'daftar');

  writeFileSync(info.outputPath('jaringan.txt'), catatan.join('\n'));
  console.log(`jaringan: ${catatan.length} permintaan, ${catatan.length - sebelumIsi} setelah pengisian dimulai`);
  expect(catatan.length).toBeGreaterThan(5);
  for (const c of catatan) {
    expect(c).toMatch(new RegExp(`^GET ${baseURL}/`));
    expect(decodeURIComponent(c)).not.toMatch(new RegExp(`${NAMA}|Bank Uji|300|600000000|2026-01-15`, 'i'));
    expect(c).not.toContain('?');
  }
});

test('isi IndexedDB terenkripsi dan kuncinya tidak bisa diekspor', async ({ page }) => {
  await jalani(page);
  const isi = await page.evaluate(async () => {
    const db = await new Promise<IDBDatabase>((ya) => { const r = indexedDB.open('cafaraid'); r.onsuccess = () => ya(r.result); });
    const ambil = (toko: string) => new Promise<any[]>((ya) => { const r = db.transaction(toko).objectStore(toko).getAll(); r.onsuccess = () => ya(r.result); });
    const [r] = await ambil('kasus');
    const [k] = await ambil('kunci');
    return { kolom: Object.keys(r).sort(), teks: new TextDecoder('latin1').decode(r.isi), panjang: r.isi.byteLength, ekspor: k.extractable, lokal: JSON.stringify({ ...localStorage, ...sessionStorage }) };
  });
  expect(isi.kolom).toEqual(['id', 'isi', 'iv']);
  expect(isi.panjang).toBeGreaterThan(300);
  expect(isi.teks).not.toContain(NAMA);
  expect(isi.teks).not.toContain('pewaris');
  expect(isi.ekspor).toBe(false);
  expect(isi.lokal).not.toContain(NAMA);
});

test('cadangan web dibuka mesin native, dan cadangan native dipulihkan di web', async ({ page }, info) => {
  expect(JEJAK, 'jalankan tools/gerbang-2.sh dulu').toBeTruthy();
  await jalani(page);
  await klik(page, 'Simpan');
  await tunggu(page, 'daftar');
  await klik(page, 'Buat cadangan');
  await page.getByLabel('Kata sandi cadangan').fill(SANDI);
  await page.getByLabel('Ulangi kata sandi').fill(SANDI);
  const [unduhan] = await Promise.all([page.waitForEvent('download'), page.getByRole('dialog').getByRole('button', { name: 'Buat cadangan' }).click()]);
  const dariWeb = info.outputPath('web.cafaraid');
  await unduhan.saveAs(dariWeb);
  expect(readFileSync(dariWeb).includes(NAMA)).toBe(false);
  const baca = spawnSync(JEJAK!, ['baca', dariWeb], { encoding: 'utf8' });
  expect(baca.status, baca.stderr).toBe(0);
  const isi = JSON.parse(baca.stdout);
  expect(isi.kasus).toHaveLength(1);
  expect(isi.kasus[0].kasus.pewaris.nama).toBe(NAMA);

  const dariNative = info.outputPath('native.cafaraid');
  expect(spawnSync(JEJAK!, ['tulis', dariNative]).status).toBe(0);
  const pulihkan = async (sandi: string) => {
    await page.getByLabel('Berkas .cafaraid').setInputFiles(dariNative);
    await page.getByLabel('Kata sandi cadangan').fill(sandi);
    await page.getByRole('dialog').getByRole('button', { name: 'Pulihkan', exact: true }).click();
  };
  await klik(page, 'Pulihkan cadangan');
  await pulihkan('sandi-yang-salah');
  await expect(page.getByRole('dialog').getByRole('alert')).toContainText('Kata sandi salah');
  await expect(page.locator('li h2')).toHaveCount(1);
  await pulihkan(SANDI);
  await expect(page.locator('li h2')).toHaveCount(21);
  await expect(page.getByRole('status').filter({ hasText: 'dipulihkan' })).toHaveText('20 kasus dipulihkan.');
});
