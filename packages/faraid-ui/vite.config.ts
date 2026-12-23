import { resolve } from 'node:path';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [tailwindcss(), svelte()],
  resolve: { dedupe: ['svelte'], conditions: process.env.VITEST ? ['browser'] : undefined },
  server: { fs: { allow: [resolve(import.meta.dirname, '../..'), resolve(import.meta.dirname, '../../../caui')] } },
  test: {
    environment: 'jsdom',
    include: ['tes/**/*.test.ts'],
    fsModuleCache: true,
    maxWorkers: 2
  }
});
