// assets and revision are supplied by scripts/offline.mjs.
const prefix = 'ebbstreet|' + self.registration.scope + '|';
const cacheName = prefix + revision;
self.addEventListener('install', event => {
  event.waitUntil(caches.open(cacheName).then(cache => cache.addAll(
    assets.map(file => new Request(new URL(file, self.registration.scope), { cache: 'reload' }))
  )));
});
self.addEventListener('activate', event => {
  event.waitUntil((async () => {
    for (const old of await caches.keys()) {
      if (old.startsWith(prefix) && old !== cacheName) await caches.delete(old);
    }
    await self.clients.claim();
  })());
});
self.addEventListener('fetch', event => {
  const { request } = event;
  const scope = self.registration.scope;
  if (request.method !== 'GET' || !request.url.startsWith(scope)) return;
  const path = request.url.slice(scope.length).split('?')[0];
  const file = path === '' || path.endsWith('/') ? path + 'index.html' : path;
  if (!assets.includes(file)) return;
  event.respondWith(caches.open(cacheName).then(async cache =>
    await cache.match(new URL(file, scope)) ?? fetch(request)
  ));
});
