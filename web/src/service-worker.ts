/// <reference types="@sveltejs/kit" />
/// <reference lib="webworker" />
import { build, files, prerendered, version } from '$service-worker';

const sw = self as unknown as ServiceWorkerGlobalScope;
const LACI = `cafaraid-${version}`;
const ASET = [...build, ...files, ...prerendered];

// The whole site is stored at once, so it works offline after the first load.
sw.addEventListener('install', (e) => {
  e.waitUntil(caches.open(LACI).then((c) => c.addAll(ASET)));
});

sw.addEventListener('activate', (e) => {
  e.waitUntil(
    (async () => {
      for (const k of await caches.keys()) if (k.startsWith('cafaraid-') && k !== LACI) await caches.delete(k);
      await sw.clients.claim();
    })()
  );
});

sw.addEventListener('fetch', (e) => {
  const url = new URL(e.request.url);
  if (e.request.method !== 'GET' || url.origin !== sw.location.origin) return;
  e.respondWith(
    (async () => (await (await caches.open(LACI)).match(url.pathname)) ?? fetch(e.request))()
  );
});
