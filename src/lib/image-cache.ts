const MAX_RETAINED_IMAGES = 240;
const MAX_CONCURRENT_PRELOADS = 6;

const retained = new Map<string, HTMLImageElement>();
const pending = new Map<string, Promise<void>>();
let queue: string[] = [];
let active = 0;

function retain(src: string, image: HTMLImageElement) {
  retained.delete(src);
  retained.set(src, image);
  if (retained.size <= MAX_RETAINED_IMAGES) return;
  const oldest = retained.keys().next().value;
  if (oldest !== undefined) retained.delete(oldest);
}

export function isImageReady(src: string) {
  return retained.has(src);
}

export function markImageReady(src: string) {
  const image = retained.get(src) ?? new Image();
  if (!image.src) image.src = src;
  retain(src, image);
}

export function preloadImage(src: string): Promise<void> {
  const ready = retained.get(src);
  if (ready) {
    retain(src, ready);
    return Promise.resolve();
  }
  const existing = pending.get(src);
  if (existing) return existing;
  const image = new Image();
  image.src = src;
  const task = image
    .decode()
    .then(
      () => retain(src, image),
      () => {}
    )
    .finally(() => pending.delete(src));
  pending.set(src, task);
  return task;
}

export function prefetchImages(sources: string[]) {
  queue = sources.filter((src) => !retained.has(src) && !pending.has(src));
  drainQueue();
}

function drainQueue() {
  while (active < MAX_CONCURRENT_PRELOADS) {
    const src = queue.shift();
    if (!src) return;
    active += 1;
    void preloadImage(src).finally(releaseSlot);
  }
}

function releaseSlot() {
  active -= 1;
  drainQueue();
}
