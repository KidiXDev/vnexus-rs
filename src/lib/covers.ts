import { convertFileSrc } from '@tauri-apps/api/core';

import { isImageReady } from '@/lib/image-cache';
import type { VndbContentConfig, VndbImage } from '@/types/models';

const SMALL_COVER_WIDTH = 320;

const explicitLimit = { safe: 0, suggestive: 1, explicit: 2 } as const;
const violenceLimit = { safe: 0, mild: 1, graphic: 2 } as const;

export function imageAllowed(image: VndbImage, config: VndbContentConfig) {
  return (
    config.filtered === 'show' ||
    (image.sexual <= explicitLimit[config.explicit] &&
      image.violence <= violenceLimit[config.violence])
  );
}

export function localImage(path: string): string {
  return convertFileSrc(path, 'cover');
}

function toUrl(value: string | null): string | undefined {
  if (!value) return undefined;
  if (/^https:\/\//iu.test(value) || value.startsWith('data:')) return value;
  return localImage(value);
}

export function coverSources(cover320: string | null, cover640: string | null) {
  const small = toUrl(cover320);
  const large = toUrl(cover640) ?? small;
  return { src: small ?? large, large };
}

export function coverSource(
  cover320: string | null,
  cover640: string | null,
  displayWidth: number
): string | undefined {
  const { src, large } = coverSources(cover320, cover640);
  if (!large) return src;
  const pixelRatio = globalThis.devicePixelRatio || 1;
  return displayWidth * pixelRatio > SMALL_COVER_WIDTH || isImageReady(large)
    ? large
    : src;
}

export function remoteImage(
  image: { url: string; thumbnailUrl: string | null },
  full = false
): string {
  return full ? image.url : (image.thumbnailUrl ?? image.url);
}
