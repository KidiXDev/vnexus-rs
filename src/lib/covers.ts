import { convertFileSrc } from '@tauri-apps/api/core';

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
