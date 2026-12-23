import { AxeBuilder } from '@axe-core/playwright';
import { expect, test } from '@playwright/test';
import { CONTOH, NAMA, jalani, klik, lanjut, layar, tunggu } from './bantu';

test('UX-1: pertanyaan pertama tampil setelah satu ketukan', async ({ page }) => {
  await page.goto('/');
  await tunggu(page, 'sambutan');
  await klik(page, 'Mulai');
  await expect(page.getByRole('heading', { name: 'Siapa yang wafat?' })).toBeVisible();
});

test('UX-2: kasus contoh sampai ke Output maksimal 18 layar, dengan angka yang benar', async ({ page }) => {
  const dilihat: string[] = [];
  await jalani(page, async (id) => dilihat.push(id));
  const sebelumOutput = dilihat.filter((x) => x !== 'sambutan' && x !== 'hasil');
  console.log(`UX-2: ${sebelumOutput.length} layar: ${sebelumOutput.join(' ')}`);
  expect(sebelumOutput.length).toBeLessThanOrEqual(18);
  // 300 + 600/2 - 10 - 90 = 500 million. Shares from the vectors: 1/8, 1/6, 17/36, 17/72.
  const teks = await page.locator('[data-layar="hasil"]').innerText();
  for (const t of ['Rp500.000.000', '1/8', '1/6', '17/36', '17/72', 'Rp62.500.000', 'Rp83.333.333', 'Rp236.111.111', 'Rp118.055.555']) {
    expect(teks).toContain(t);
  }
});

test('UX-3: muat ulang di setiap langkah tidak menghilangkan isian', async ({ page }) => {
  const isian = () =>
    page.locator('[data-layar] input:not([type=file])').evaluateAll((e) =>
      (e as HTMLInputElement[]).map((x) => (x.type === 'radio' || x.type === 'checkbox' ? String(x.checked) : x.value))
    );
  await jalani(page, async (id) => {
    if (id === 'sambutan') return;
    await page.locator('h1').click();
    const sebelum = await isian();
    await page.waitForTimeout(150);
    await page.reload();
    if (id === 'hasil') {
      await tunggu(page, 'daftar');
      await klik(page, /^Buka /);
    } else await klik(page, 'Lanjutkan kasus');
    await tunggu(page, id);
    expect(await isian(), id).toEqual(sebelum);
  });
});

test('UX-4: tidak ada geser horizontal di 360 px', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 740 });
  const cek = async (id: string) => {
    const lebar = await page.evaluate(() => document.documentElement.scrollWidth);
    expect(lebar, id).toBeLessThanOrEqual(360);
  };
  await jalani(page, async (id) => {
    if (id === 'proses' || id === 'hasil') await page.evaluate(() => document.querySelectorAll('details').forEach((d) => (d.open = true)));
    await cek(id);
  });
  await klik(page, 'Simpan');
  await tunggu(page, 'daftar');
  await cek('daftar');
});

for (const tema of ['light', 'dark'] as const) {
  test(`UX-5: axe tanpa pelanggaran serius, tema ${tema}`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: tema, reducedMotion: 'reduce' });
    const temuan: string[] = [];
    let diperiksa = 0;
    const axe = async (id: string) => {
      const r = await new AxeBuilder({ page }).analyze();
      diperiksa++;
      for (const v of r.violations) {
        if (v.impact === 'serious' || v.impact === 'critical') temuan.push(`${id}: ${v.id} ${v.nodes.slice(0, 3).map((n) => `${n.target} ${n.any[0]?.message ?? ''}`).join(' | ')}`);
      }
    };
    await jalani(page, axe);
    await klik(page, 'Simpan');
    await tunggu(page, 'daftar');
    await axe('daftar');
    await klik(page, 'Buat cadangan');
    await expect(page.getByLabel('Ulangi kata sandi')).toBeVisible();
    await axe('dialog cadangan');
    console.log(`axe ${tema}: ${diperiksa} layar, ${temuan.length} pelanggaran serius`);
    expect(temuan).toEqual([]);
  });
}

test('UX-6: seluruh wizard selesai dengan keyboard', async ({ page }) => {
  await page.goto('/');
  await tunggu(page, 'sambutan');
  const kb = page.keyboard;
  /** Tabs forward until the focused control has this accessible name. */
  const fokus = async (nama: RegExp) => {
    for (let i = 0; i < 60; i++) {
      await kb.press('Tab');
      const n = await page.evaluate(() => {
        const e = document.activeElement as HTMLInputElement | null;
        return e?.getAttribute('aria-label') ?? e?.labels?.[0]?.textContent?.trim() ?? e?.textContent?.trim() ?? '';
      });
      if (nama.test(n)) return;
    }
    throw new Error(`tidak terjangkau dengan Tab: ${nama}`);
  };
  const tekan = async (nama: RegExp, tombol = 'Enter') => { await fokus(nama); await kb.press(tombol); };
  const maju = () => tekan(/^Lanjut$/);
  await tekan(/^Mulai$/);
  await tunggu(page, 'A1'); await tekan(/^Laki-laki$/, 'Space'); await maju();
  await tunggu(page, 'A2'); await tekan(/^Ya$/, 'Space'); await maju();
  await tunggu(page, 'A3'); await tekan(/^Belum tahu$/);
  await tunggu(page, 'B1'); await tekan(/^Ya, istri/, 'Space'); await maju();
  await tunggu(page, 'B2');
  // A radio group is one Tab stop; the arrow keys choose inside it.
  await tekan(/hidup$|wafat$/, 'ArrowDown'); await tekan(/hidup$|wafat$/, 'Space'); await maju();
  await tunggu(page, 'B3'); await tekan(/^Tambah Anak laki-laki$/); await tekan(/^Tambah Anak perempuan$/); await maju();
  await tunggu(page, 'B4'); await maju();
  await tunggu(page, 'B6'); await tekan(/hidup$|wafat$/, 'ArrowDown'); await maju();
  await tunggu(page, 'B8'); await tekan(/^Tidak ada$/, 'Space'); await maju();
  await tunggu(page, 'C1'); await fokus(/^Rumah$/); await kb.type('500 juta'); await maju();
  for (const q of ['C2', 'C3', 'C4', 'D1', 'D2', 'D3']) { await tunggu(page, q); await maju(); }
  await tunggu(page, 'periksa'); await tekan(/^Hitung pembagian$/);
  await tunggu(page, 'proses'); await tekan(/^Lihat hasil$/);
  await tunggu(page, 'hasil');
  await expect(page.locator('[data-layar="hasil"]')).toContainText('Rp236.111.111');
});

test('kasus bukan Muslim dan kasus yang tidak didukung tidak menampilkan angka', async ({ page }) => {
  await page.goto('/');
  await klik(page, 'Mulai');
  await tunggu(page, 'A1');
  await page.getByLabel('Perempuan', { exact: true }).check();
  await lanjut(page);
  await tunggu(page, 'A2');
  await page.getByLabel('Tidak', { exact: true }).check();
  await lanjut(page);
  await tunggu(page, 'bukan-muslim');
  expect(await page.locator('main').innerText()).not.toMatch(/Rp\d|\d\/\d/);
});

test('ganti nama, salin, hapus dengan konfirmasi, dan batas gratis', async ({ page }) => {
  await page.goto('/');
  await klik(page, 'Lihat contoh');
  await tunggu(page, 'periksa');
  await page.waitForTimeout(200);
  await page.reload();
  await klik(page, 'Lihat semua kasus');
  await tunggu(page, 'daftar');
  await klik(page, /^Ganti nama /);
  await page.getByLabel('Nama kasus', { exact: true }).fill('Keluarga uji');
  await klik(page, 'Simpan nama');
  await expect(page.getByRole('heading', { name: 'Keluarga uji', exact: true })).toBeVisible();
  await klik(page, 'Salin Keluarga uji');
  await expect(page.locator('li h2')).toHaveCount(2);
  await klik(page, 'Salin Keluarga uji');
  await expect(page.locator('li h2')).toHaveCount(3);
  await klik(page, 'Salin Keluarga uji');
  await expect(page.getByRole('alert')).toContainText('sampai 3 kasus');
  await klik(page, 'Hapus Keluarga uji');
  await klik(page, 'Batal');
  await expect(page.locator('li h2')).toHaveCount(3);
  await klik(page, 'Hapus Keluarga uji');
  await klik(page, 'Ya, hapus');
  await expect(page.locator('li h2')).toHaveCount(2);
  await page.reload();
  await klik(page, 'Lihat semua kasus');
  await expect(page.locator('li h2')).toHaveCount(2);
  expect(await layar(page)).toBe('daftar');
  expect(CONTOH.length).toBe(16);
  expect(NAMA).not.toBe('');
});
