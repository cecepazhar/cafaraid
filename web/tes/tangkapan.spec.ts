import { mkdirSync } from 'node:fs';
import { test } from '@playwright/test';
import { jalani, klik, tunggu } from './bantu';

// Screenshots for a person to look at. Run with TANGKAPAN=<folder>.
const FOLDER = process.env.TANGKAPAN;
for (const lebar of [360, 768, 1280]) {
  for (const tema of ['light', 'dark'] as const) {
    test(`tangkapan ${lebar} ${tema}`, async ({ page }) => {
      test.skip(!FOLDER, 'TANGKAPAN tidak diisi');
      mkdirSync(FOLDER!, { recursive: true });
      await page.setViewportSize({ width: lebar, height: lebar === 360 ? 740 : 900 });
      await page.emulateMedia({ colorScheme: tema, reducedMotion: 'reduce' });
      const potret = (id: string) => page.screenshot({ path: `${FOLDER}/${id}-${lebar}-${tema}.png`, fullPage: true });
      await jalani(page, async (id) => {
        if (['sambutan', 'A1', 'B3', 'B8', 'C1', 'D2', 'periksa', 'proses', 'hasil'].includes(id)) await potret(id);
      });
      await klik(page, 'Simpan');
      await tunggu(page, 'daftar');
      await potret('daftar');
    });
  }
}
