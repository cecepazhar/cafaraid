import { expect, test } from '@playwright/test';
import { CONTOH, klik, lanjut, tunggu } from './bantu';

// Runs against a build without FARAID_ATURAN=draf: UJI_PRODUKSI=1 playwright test produksi
test('build produksi tidak menampilkan angka dari aturan yang belum disetujui', async ({ page }) => {
  test.skip(!process.env.UJI_PRODUKSI, 'butuh build produksi');
  await page.goto('/');
  await tunggu(page, 'sambutan');
  await expect(page.getByText('DRAF: aturan belum direview')).toHaveCount(0);
  await klik(page, 'Mulai');
  for (const [id, isi] of CONTOH) {
    await tunggu(page, id);
    await isi(page);
    await lanjut(page);
  }
  await klik(page, 'Hitung pembagian');
  await tunggu(page, 'proses');
  await expect(page.locator('[data-status="TidakDidukung"]')).toBeVisible();
  const teks = await page.locator('main').innerText();
  console.log(teks);
  expect(teks).not.toMatch(/\d\/\d|%|Rp236|Rp118|Rp83|Rp62/);
});
