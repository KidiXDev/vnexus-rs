import { convertFileSrc } from '@tauri-apps/api/core';
import type { VndbContentConfig, VndbImage } from '@/types/models';

const explicitLimit = { safe: 0, suggestive: 1, explicit: 2 } as const;
const violenceLimit = { safe: 0, mild: 1, graphic: 2 } as const;

export function imageAllowed(image: VndbImage, config: VndbContentConfig) {
  return (
    config.filtered === 'show' ||
    (image.sexual <= explicitLimit[config.explicit] &&
      image.violence <= violenceLimit[config.violence])
  );
}

function toUrl(value: string | null): string | undefined {
  if (!value) return undefined;
  if (
    /^https:\/\//iu.test(value) ||
    value.startsWith('asset:') ||
    value.startsWith('data:')
  )
    return value;
  return convertFileSrc(value);
}

export function coverSources(cover320: string | null, cover640: string | null) {
  const small = toUrl(cover320);
  const large = toUrl(cover640) ?? small;
  return {
    src: small ?? large,
    large,
    srcSet:
      small && large && small !== large
        ? `${small} 320w, ${large} 640w`
        : undefined
  };
}

export function remoteImage(
  image: { url: string; thumbnailUrl: string | null },
  full = false
): string {
  return full ? image.url : (image.thumbnailUrl ?? image.url);
}
