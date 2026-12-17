const VERSION = "__VERSION__";
const FILES = __FILES__;
const CACHE = `korsosql-${VERSION}`;
const FALLBACK_PAGE = "/piikki/";

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches
      .open(CACHE)
      .then((cache) => cache.addAll(FILES))
      .then(() => self.skipWaiting()),
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) => Promise.all(keys.filter((key) => key.startsWith("korsosql-") && key !== CACHE).map((key) => caches.delete(key))))
      .then(() => self.clients.claim()),
  );
});

self.addEventListener("fetch", (event) => {
  const request = event.request;
  const url = new URL(request.url);
  if (request.method !== "GET" || url.origin !== self.location.origin || url.pathname.startsWith("/api/") || url.pathname === "/p2p") {
    return;
  }
  if (url.pathname.startsWith("/vendor/")) {
    event.respondWith(fromCacheFirst(request));
    return;
  }
  event.respondWith(fromNetworkFirst(request));
});

async function fromCacheFirst(request) {
  const cached = await caches.match(request, { ignoreSearch: true });
  return cached || fetchAndKeep(request);
}

async function fromNetworkFirst(request) {
  try {
    return await fetchAndKeep(request);
  } catch (error) {
    const cached = await caches.match(request, { ignoreSearch: true });
    if (cached) {
      return cached;
    }
    if (request.mode === "navigate") {
      const page = await caches.match(FALLBACK_PAGE);
      if (page) {
        return page;
      }
    }
    throw error;
  }
}

async function fetchAndKeep(request) {
  const response = await fetch(request);
  if (response.ok && response.type === "basic") {
    const cache = await caches.open(CACHE);
    await cache.put(request, response.clone());
  }
  return response;
}
