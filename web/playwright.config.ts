import { defineConfig } from '@playwright/test';

// PW_KANAL=msedge uses the installed Edge. Empty uses the Chromium that Playwright downloads.
const channel = process.env.PW_KANAL || undefined;

export default defineConfig({
  testDir: 'tes',
  outputDir: 'test-results',
  fullyParallel: true,
  workers: 3,
  timeout: 90_000,
  reporter: [['list']],
  use: { baseURL: 'http://127.0.0.1:4320', channel, locale: 'id-ID', reducedMotion: 'reduce' },
  webServer: { command: 'pnpm run preview', url: 'http://127.0.0.1:4320', reuseExistingServer: false }
});
