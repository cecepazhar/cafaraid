import { resolve } from 'node:path';
import { sveltekit } from '@sveltejs/kit/vite';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [tailwindcss(), sveltekit()],
  // The shared wizard lives outside this folder; one copy of Svelte and CAUI must serve both.
  resolve: { dedupe: ['svelte', '@cecepazhar/caui'] },
  define: { __BATAS_KASUS__: JSON.stringify(Number(process.env.FARAID_BATAS_KASUS ?? 3)) },
  server: { fs: { allow: [resolve(import.meta.dirname, '..'), resolve(import.meta.dirname, '../../caui')] } }
});
