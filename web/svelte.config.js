import adapter from '@sveltejs/adapter-static';

// Unset means production: rules without an approval never show a number.
const jenis = process.env.FARAID_ATURAN === 'draf' ? 'draf' : 'produksi';

/** @type {import('@sveltejs/kit').Config} */
export default {
  kit: {
    alias: { $faraid: '../packages/faraid-ui/src/lib', $wasm: `../packages/faraid-ui/wasm/${jenis}` },
    adapter: adapter(),
    csp: {
      mode: 'hash',
      directives: {
        'default-src': ['none'],
        'script-src': ['self', 'wasm-unsafe-eval'],
        'style-src': ['self', 'unsafe-inline'],
        'img-src': ['self', 'data:', 'blob:'],
        'font-src': ['self'],
        // The site talks to its own static files only. Case data has nowhere to go.
        'connect-src': ['self'],
        'manifest-src': ['self'],
        'worker-src': ['self'],
        'base-uri': ['none'],
        'form-action': ['none']
      }
    }
  }
};
